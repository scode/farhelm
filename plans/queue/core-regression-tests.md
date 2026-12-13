# Close helm, supervisor, and desktop Settings/UI regression test gaps

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `core-regression-tests`
- Dependencies: none.

## The goal

Execute the 14 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
`review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes": **one reviewable commit, bookmark, and
draft PR per outcome** in a single linear stack.

Each PR carries:

- the agreed code, test, documentation, and/or specification changes for its outcome (never split `fix spec+code` across
  PRs);
- removal of its `review_feedback_queue/<file>` file and its line in `review_feedback_queue/INDEX.md`;
- graduation of its entry from `TRIAGE_OUTCOMES.md` to the end of `TRIAGE_OUTCOMES_ARCHIVE.md` with its final
  `Execution:` field recording the jj change ID, bookmark, and backfilled draft PR URL;
- any required changelog fragment per `AGENTS.md`, "Changelog fragments";
- any spec rule edit from `## Spec compliance` that belongs to the behavior that PR changes.

Planned stack (one draft PR per outcome):

1. PR 01 (`plan/core-regression-tests/01-hook-log-parser-drops`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-hook-log-parser-drops-identity-pair.md`
   (`review_feedback_queue/trailing-hook-log-parser-drops-identity-pair.md`)
2. PR 02 (`plan/core-regression-tests/02-pinned-uninstall-test-cannot`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-pinned-uninstall-test-cannot-tell-pins.md`
   (`review_feedback_queue/trailing-pinned-uninstall-test-cannot-tell-pins.md`)
3. PR 03 (`plan/core-regression-tests/03-marked-menu-close-test`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-marked-menu-close-test-no-stays-open-control.md`
   (`review_feedback_queue/trailing-marked-menu-close-test-no-stays-open-control.md`)
4. PR 04 (`plan/core-regression-tests/04-tailscale-approved-path-untested`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-tailscale-approved-path-untested.md`
   (`review_feedback_queue/trailing-tailscale-approved-path-untested.md`)
5. PR 05 (`plan/core-regression-tests/05-claude-refused-start-command`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-claude-refused-start-command-restart-untested.md`
   (`review_feedback_queue/trailing-claude-refused-start-command-restart-untested.md`)
6. PR 06 (`plan/core-regression-tests/06-blocked-alert-master-switch`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-blocked-alert-master-switch-untested.md`
   (`review_feedback_queue/trailing-blocked-alert-master-switch-untested.md`)
7. PR 07 (`plan/core-regression-tests/07-ntfy-criteria-refusal-test`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-ntfy-criteria-refusal-test-unchecked.md`
   (`review_feedback_queue/trailing-ntfy-criteria-refusal-test-unchecked.md`)
8. PR 08 (`plan/core-regression-tests/08-restart-extra-instructions-untested`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-restart-extra-instructions-untested.md`
   (`review_feedback_queue/trailing-restart-extra-instructions-untested.md`)
9. PR 09 (`plan/core-regression-tests/09-credential-delete-refusal-close`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-credential-delete-refusal-close-untested.md`
   (`review_feedback_queue/trailing-credential-delete-refusal-close-untested.md`)
10. PR 10 (`plan/core-regression-tests/10-custom-agent-delete-close`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-custom-agent-delete-close-untested.md`
    (`review_feedback_queue/trailing-custom-agent-delete-close-untested.md`)
11. PR 11 (`plan/core-regression-tests/11-tensorlake-key-clear-close`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-tensorlake-key-clear-close-untested.md`
    (`review_feedback_queue/trailing-tensorlake-key-clear-close-untested.md`)
12. PR 12 (`plan/core-regression-tests/12-cmd-w-double-tap`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-cmd-w-double-tap-test-overstates.md`
    (`review_feedback_queue/trailing-cmd-w-double-tap-test-overstates.md`)
13. PR 13 (`plan/core-regression-tests/13-cursor-test-real-program`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-cursor-test-real-program.md` (`review_feedback_queue/trailing-cursor-test-real-program.md`)
14. PR 14 (`plan/core-regression-tests/14-mac-tunnel-click-test`): `TRIAGE_OUTCOMES.md` heading
    `## trailing-mac-tunnel-click-test.md` (`review_feedback_queue/trailing-mac-tunnel-click-test.md`)

### Acceptance criteria and execution complexity gate

Each PR must satisfy the verbatim **Completion criteria** recorded in its `TRIAGE_OUTCOMES.md` entry (quoted below under
`## Decisions already made`), the maintainer's 2026-12-13 planning answers below, and all applicable spec rules in
`## Spec compliance`.

**Execution complexity gate:** On every code-changing outcome, if implementing the fix reveals significant complexity
that this plan did not anticipate, stop before building complex unapproved machinery, push consistent earlier PRs, and
use `queue block` (`plans/.agents/executing.md`, "Executing one plan", step 10) to explain the cause so the maintainer
can decide whether to simplify, drop, or accept the complexity. This is a judgment gate on actual complexity, not a
line-count threshold.

## Decisions already made

### Global planning decisions (maintainer submission, 2026-12-13)

- **Execution mode:** Explicit No-workhorse mode (no `scode-galaxy-brain` or `scode-model-routing`).
- **Per-PR review gate:** Single fresh-context Opus 5.5 agent at high effort with the general review charter (no swarm).
- **Complexity gate:** Actual-complexity gate only (block via `queue block` on unexpected significant complexity; no
  line-count gate).

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-hook-log-parser-drops-identity-pair.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm/src/hook.rs:422-458, run_inner emits
  `Outcome::detail("bad-payload", reason).about(&report.conversation, &report.source)` for sub-agent refusals
  (`subagent-report`, `agent-id-not-a-string`) and finish_report emits
  `Outcome::detail("write-failed", error.to_string()).about(&report.conversation, &report.source)...`; hook.rs:142
  explicitly documents `write-failed No such file or directory (os error 2) conv-1 -`. In
  crates/farhelm-supervisor/src/hook_report.rs:585-602, parse_log_line matches only "acked", "refused" (with unreadable
  special case), and "written" | "refused"; both "write-failed" and "bad-payload" fall into `_ => (None, payload)`,
  leaving `about` as None and putting `<conversation> <source>` inside `detail`. In
  crates/farhelm/tests/e2e/hook_identity.rs:2598, antigravity_hook_writes_json_on_early_exit_and_write_failure calls
  `assert_sole_hook_log_outcome(state.path(), "sess-blocked", "write-failed", None, None)`, asserting `about == None`
  for a line that carries `conv-x -`. No module spec rule defines parse_log_line; R-NVQND / R-86WE2 / R-3ZGTQ govern
  hook reporting behavior itself. No runtime tests were executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: Fixing the parser and tightening the one test assertion is
  a small, clean change that keeps the structured reader aligned with the documented log format and prevents future
  tests from trusting a wrong result.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Update parse_log_line in crates/farhelm-supervisor/src/hook_report.rs to split the trailing
  `<conversation> <source>` identity pair for `write-failed` lines and for `bad-payload` lines carrying a sub-agent
  refusal identity pair (without misparsing single-word or `no-reader:` bad-payload lines that have no identity pair).
  Add unit tests in hook_report.rs covering both shapes, and update
  antigravity_hook_writes_json_on_early_exit_and_write_failure in crates/farhelm/tests/e2e/hook_identity.rs to assert
  the reported identity on the `sess-blocked` `write-failed` line. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-pinned-uninstall-test-cannot-tell-pins.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm-helm/src/provisioning.rs:8049-8260,
  tailscale_uninstall_pins_the_confirmed_peer_or_refuses_peer_drift creates `relocated` with
  `relocated.same_peer(&original)` and `relocated != original` (differing only in `control_dir`) and sets
  `confirmed = relocated` for `change == "none"`. Lines 8231-8237 assert that every line of `confirmed.options()`
  appears in the sign-in receipt (`ssh-options`). However, TailscaleSshAccess::options() in
  crates/farhelm-helm/src/ssh/tailscale.rs:167-183 returns only HostName, HostKeyAlias, UserKnownHostsFile, static
  options, and ProxyCommand — it omits control_dir and ControlPath. Thus `confirmed.options() == original.options()`, so
  the setup-master check cannot distinguish the confirmation pin from the planning pin. (The backend-step check at line
  8257 uses `SshAccess` PartialEq, which includes control_dir, and SetupSignIn::establish_for_run in
  crates/farhelm-helm/src/provisioning/setup_sign_in.rs:510-527 correctly uses transport.prepared_access().) Governs
  R-HG9BC and R-HMDVC (both cite this test in enforced_by). No runtime tests were executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: The test already goes to the trouble of creating a
  relocated pin specifically to distinguish the confirmation setup connection from the planning one; adding one
  assertion on the recorded socket path finishes what the test already set out to check at negligible cost.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Strengthen tailscale_uninstall_pins_the_confirmed_peer_or_refuses_peer_drift in
  crates/farhelm-helm/src/provisioning.rs so that for the accepted (`change == "none"`) case it also asserts that the
  sign-in fixture's recorded SSH arguments contain the ControlPath / `-S` socket under `confirmed`'s control directory
  (`confirmed_access.control_socket(root.path(), SharedConnection::Provisioning)`), distinguishing the confirmation pin
  from `original`. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that
  plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-marked-menu-close-test-no-stays-open-control.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs:359-415,
  a_marked_context_menu_closes_when_its_lifecycle_actions_change opens the right-press marked menu (menu_lifecycle =
  true), pushes a listing change that changes lifecycle actions and asserts `!drawn(cx, MENU_ID)`, then reopens and
  pushes a listing leaving only one mark and asserts `!drawn(cx, MENU_ID)`. It never pushes a non-changing listing (e.g.
  unchanged rows or an updated activity timestamp) and asserts `drawn(cx, MENU_ID)`. Checked all occurrences of MENU_ID
  and menu_lifecycle across crates/gui/farhelm-gui/src/session_list/ (marking.rs, marking_tests.rs, bulk_tests.rs,
  context_menu_tests.rs, attention/tests.rs): no test exercises `menu_lifecycle == true` staying open across a push.
  Shipped code in marking.rs:561-604 (`marks_projected`) implements the condition properly. Related product rule:
  R-3VDST in CONTRACT/session-list.md. No runtime tests were executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: Adding one non-changing push and a stays-open assertion to
  the existing test is a few lines of work and prevents a regression that would make the menu vanish under the user's
  pointer whenever live sessions update.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: In a_marked_context_menu_closes_when_its_lifecycle_actions_change
  (crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs), push a session-listing update that keeps the same
  marked rows and offered lifecycle/metadata actions (e.g. changing only an activity stamp) before the first changing
  push, and assert that the marked menu remains drawn. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-tailscale-approved-path-untested.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm-helm/src/agent_requests.rs:17655-17739,
  host_add_tailscale_is_checked_before_the_card_and_answered_by_the_user sends only two Allow answers:
  `{destination: "ssh://user@dev", tailscale: true}` (400 Bad Request) and
  `{destination: "ssh://user@dev", tailscale: false}` (204 No Content -> `HostAddAccepted { tailscale: false }`).
  Searching crates/farhelm-helm/src/agent_requests.rs and approvals.rs for `"tailscale":true` / `tailscale: true`
  confirms no helm test posts an Allow with `tailscale: true` and a valid destination. Shipped code in
  approvals.rs:779-794 and agent_requests.rs:3709 correctly validates and forwards `tailscale: true`. Product rules
  R-BMVF5 and R-5VGK6 (CONTRACT/agent-cli-launch.md) require accepting edited Tailscale choices and reporting when
  approved as a Tailscale host. No runtime tests were executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: The happy path of approving a Tailscale host addition is
  the primary path of the feature, and covering it takes only a small addition to the existing helm test.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Extend host_add_tailscale_is_checked_before_the_card_and_answered_by_the_user (or add a sibling
  test) in crates/farhelm-helm/src/agent_requests.rs to approve a valid Tailscale host-add card with `tailscale: true`
  (including approving a non-Tailscale request with `tailscale: true` if helpful), asserting HTTP 204 and
  `AgentReply::HostAddAccepted { tailscale: true, .. }`. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-claude-refused-start-command-restart-untested.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). R-3NW63 (crates/farhelm-supervisor/src/service/core/INTERNALS.md:267-271,
  enforced_by: review) specifies that a start command failing pre-stop checks only loses the fresh option and resumes
  unchecked with a warning. Shipped code in crates/farhelm-supervisor/src/service/core.rs:13154-13166 implements this
  correctly (logs a warning and sets `fresh_start = None` on `Err` from `fresh_restart_argv`). Searching crates/
  confirms no test exercises `fresh_restart_argv` returning `Err` during Claude Restart: every fixture in
  crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs uses a valid start command. Likewise, for R-K0Y45
  (INTERNALS.md:283-291), a_transcript_that_is_not_a_file_still_resumes tests only a directory (`Transcript::NotAFile`),
  not a dangling symlink or FIFO. No runtime tests were executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: Adding a small test to the existing Claude restart suite
  directly protects the safety promise that an invalid start command cannot turn a working Restart into a refusal during
  future refactors.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Add a test in crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs where a Claude
  session has a missing transcript and a stored start command that fails pre-stop validation (e.g. invalid placeholder
  or non-executable argv), and assert that Restart still succeeds and runs the resume command. Optionally add a
  dangling-symlink transcript case to pin symlink non-following under R-K0Y45. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 06: `trailing-blocked-alert-master-switch-untested.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm-proto/src/ntfy.rs:262-264,
  `Settings::sends_blocked_alerts` is `self.enabled && self.notify_blocked && !self.topic.is_empty()`, and
  AlertKind::sends in crates/farhelm-helm/src/ntfy.rs:436-441 delegates `Self::Blocked` to it, matching R-0880Z
  (CONTRACT/notifications-alerts.md:220-235). However,
  waiting_alerts_need_the_master_switch_the_waiting_switch_and_a_topic (crates/farhelm-proto/src/ntfy.rs:650-673) tests
  only `sends_waiting_alerts()`, and blocked_alerts_follow_their_switch_and_carry_the_reason
  (crates/farhelm-helm/src/ntfy_tests.rs:1010-1055) keeps both the master switch and waiting switch on throughout (and
  the later grace-period / quiet-hours tests in ntfy_tests.rs at lines 2001, 2038, 2352 also keep the master switch on).
  Thus no test verifies that `sends_blocked_alerts` returns false when the master switch is off or topic is empty, or
  true when waiting alerts are off. No runtime tests were executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: Extending the small switch-gating unit test takes only a
  few lines and directly guards a privacy-relevant gate that prevents agent-written reasons from being posted to ntfy
  when alerts are switched off.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Extend the switch-gating unit tests in crates/farhelm-proto/src/ntfy.rs (beside
  waiting_alerts_need_the_master_switch_the_waiting_switch_and_a_topic) to cover `Settings::sends_blocked_alerts`: true
  with master on, blocked on, waiting off, and topic set; false when master is off, blocked is off, or topic is empty.
  Optionally also exercise master-off in the helm sender tests in crates/farhelm-helm/src/ntfy_tests.rs. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 07: `trailing-ntfy-criteria-refusal-test-unchecked.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/farhelm-helm/src/ntfy_tests.rs:609-650,
  custom_criteria_save_keep_reset_and_refuse states in its docstring that "text over the cap is refused with the fixed
  message and changes nothing". After asserting the over-cap save returns `SaveError::Invalid` mentioning "1000
  characters" (lines 635-643), the test immediately runs the whitespace reset save (lines 644-649) without reading back
  `store.ntfy_config()` to verify that `"the build is red"` and the other settings remained intact. Shipped code in
  crates/farhelm-helm/src/ntfy.rs validates before persisting, so current behavior is correct. Related product rules:
  R-ZVSZZ (CONTRACT/agent-integration.md) and R-8BSR6 (CONTRACT/notifications-alerts.md). No runtime tests were
  executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: Adding a couple of lines to read back the stored settings
  makes the test actually check the "changes nothing" promise already written in its own docstring.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: In custom_criteria_save_keep_reset_and_refuse (crates/farhelm-helm/src/ntfy_tests.rs), read back
  the stored ntfy settings immediately after the over-cap save refusal and assert that `custom_blocked_criteria` is
  still `Some("the build is red")` (and the switches are unchanged) before proceeding to the whitespace reset save. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 08: `trailing-restart-extra-instructions-untested.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). R-WZ1M0 (CONTRACT/agent-integration.md:412-421) and R-6K6BY
  (crates/farhelm-supervisor/src/service/capture/CONTRACT.md:96-97) require sessions restarted while the blocked-agent
  instruction setting is on to receive `extra_instructions`. Shipped code threads `extra_instructions` from
  `ControlMsg::RestartSession` through handlers.rs, core.rs (`restart_session_named`, `RelaunchPlan`), host_restart.rs
  (`relaunch_into_host`), and direct_agents.rs. Searching all tests across crates/ confirms that every supervisor and
  e2e restart test still passes `extra_instructions: None`: only the helm test in
  crates/farhelm-helm/src/sessions_tests.rs:4046-4067 checks that the helm sends it on RestartSession (against a fake
  supervisor), while supervisor/e2e coverage with `Some(...)` exists only for CreateSession (hook_identity.rs:2897),
  create retry (core.rs:17741), and pure expansion (agent_kind/mod.rs:3393, 3585). No runtime tests were executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: A single focused supervisor or end-to-end test closes a
  blind spot across several internal relaunch handoffs where dropping the instructions field would otherwise fail
  completely silently.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Add a supervisor test (or extend crates/farhelm/tests/e2e/hook_identity.rs) that restarts a
  session with `extra_instructions: Some(...)` and asserts that the relaunched agent's injected start hook command
  carries `--extra-instructions` with that text (and prints it after the pointer if tested end to end). If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 09: `trailing-credential-delete-refusal-close-untested.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/settings/credential_tests.rs:220-241,
  a_close_waits_for_a_credential_delete states in its docstring (citing R-NR1D5) that "a credential Delete has no draft
  for the close question to name, so a close that went on over it would drop a refusal unseen", yet it only replies 200
  Done (`helm.reply(delete, 200, Some(json!({})))`) and asserts Settings closed. The only other test clicking
  `credential-delete` (lines 1033-1055) also replies 200 Done without a close waiting. Shipped code in
  crates/gui/farhelm-gui/src/settings/credentials/editor.rs:275-296 calls
  `editor.save_receipt.settled_other(refused, cx)` before clearing `deleting` and recording the refusal error, so the
  refusal route appears to work by inspection, though it is unexecuted here. Related rules: R-NR1D5
  (CONTRACT/settings-and-preferences.md), R-4EZSC / R-FCTN5 / R-0SXH8
  (crates/gui/farhelm-gui/src/settings/INTERNALS.md). No runtime tests were executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: Not hiding a refused Delete is the stated reason the close
  wait exists, and adding a test case for the refusal path in the existing Settings test module is small and
  straightforward.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Extend a_close_waits_for_a_credential_delete or add a sibling test in
  crates/gui/farhelm-gui/src/settings/credential_tests.rs where Escape (or Close) waits while a credential Delete is in
  flight and the helm replies with a refusal (e.g. 409), asserting that Settings remains open on Credentials, the
  credential editor is still drawn with `credential-error` showing the helm's reason, and no close prompt appears. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 10: `trailing-custom-agent-delete-close-untested.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/settings/custom_agents.rs:595-629, the Delete
  completion handler calls `editor.save_receipt.settled_other(refused, cx)` before retiring the editor on
  `Outcome::Done` or recording the error on `Outcome::Refused`, while the catalog-push path also handles
  `deleted_while_deleting`. However, the only test issuing a custom-agent Delete
  (creating_and_deleting_a_custom_agent_follows_the_catalog in crates/gui/farhelm-gui/src/settings/tests.rs:633-668)
  pushes the catalog removal, settles, asserts Settings already closed, and only then sends the 204 Delete reply — so it
  exercises only the push-first path, leaving both (a) reply-before-push close resume and (b) refused-Delete staying
  open on the agent's page with `custom-agent-error` completely untested. Furthermore, the test no longer asserts the
  post-Delete Settings page state (Add custom agent heading / removed nav entry) in a flow that keeps Settings open, and
  the comment at tests.rs:633 still says "Changes and Reply arrive together" even though the test settles between them.
  Related rules: R-NR1D5 (CONTRACT/settings-and-preferences.md), R-4EZSC / R-FCTN5
  (crates/gui/farhelm-gui/src/settings/INTERNALS.md), R-X0YPF (CONTRACT/harness-custom.md). No runtime tests were
  executed.
- Decision: Accepted Q7 per-item recommendation (`fix code`: The reply-first completion and refused-Delete paths are the
  core of the Delete completion handler, and restoring the dropped post-Delete page checks alongside them is a small,
  clean addition to the existing Settings tests.) on the 2026-12-12 triage page (submission 1). The maintainer requires
  an actual-complexity gate.
- Completion criteria: In crates/gui/farhelm-gui/src/settings/tests.rs: (1) add a test where Escape/Close waits during a
  custom-agent Delete whose 204 reply arrives before any catalog push, asserting Settings closes cleanly with no prompt;
  (2) add a test where the Delete is refused while a close waits, asserting Settings stays open on the agent's page with
  `custom-agent-error` and no prompt; (3) restore the post-Delete page assertions (Add custom agent heading and removed
  nav item) in a Delete flow that keeps Settings open; and (4) update the stale comment at line 633. If execution
  reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and
  continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 11: `trailing-tensorlake-key-clear-close-untested.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In crates/gui/farhelm-gui/src/settings/tensorlake_key.rs, Clear (lines
  519-538) calls form.empty_later(cx) before form.save_receipt.settled_other(refused, cx) ("After empty_later, so a
  waiting close sees the field emptied"), and Test (lines 577-584) passes failed = matches!(form.outcome, Some((Err(_),
  _))) to form.save_receipt.settled_other(failed, cx). Neither close-wait route is exercised by any test:
  tensorlake-key-clear is only pressed in credential_tests.rs:1238 and tensorlake_sandbox_tests.rs:334,862,910 (none
  close Settings while Clear is in flight); tensorlake-key-test close waits are tested in tensorlake_tests.rs:363-406
  (200 on clean form) and credential_tests.rs:1207-1231 (200 with typed key), never with an error reply while closing.
  Product code matches R-4EZSC and R-FCTN5 by inspection; this is a pure test-coverage gap.
- Decision: Accepted Q7 per-item recommendation (`fix code`: The deferred field-clearing order on key clear is subtle
  and load-bearing, and adding two focused tests is small and keeps regressions from slipping in.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Add GPUI tests in crates/gui/farhelm-gui/src/settings/ (credential_tests.rs or
  tensorlake_tests.rs) pinning: (1) with a typed key and tensorlake-key-clear in flight, pressing Escape/Close waits
  without prompting and closes without a save prompt once Clear returns 200; (2) with tensorlake-key-test in flight and
  a close waiting, an error reply keeps Settings open on the key form's page showing the failure outcome without
  prompting. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 12: `trailing-cmd-w-double-tap-test-overstates.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6), with a subsequent partial tightening in commit e43637614 (#5205). At
  crates/gui/farhelm-gui/src/terminal/set/tests.rs:4265-4311,
  a_second_cmd_w_while_the_tabs_close_is_in_flight_does_nothing still begins with "A double tap of a Mac's Cmd+W on a
  shell tab must not reach the session" while leaving the DELETE unanswered (only pinning the in-flight window). Commit
  e43637614 subsequently added shown_choice gating in set.rs:2594-2639 and
  a_cmd_w_after_its_tabs_close_lands_is_refused_until_the_main_terminal_shows (tests.rs:4485-4542), closing the window
  between close confirmation and main-terminal frame presentation (R-M0DN7). Once the main terminal frame is presented
  on screen AND the pushed session row stops listing the closed tab, a second Cmd+W with Skip session confirmations
  enabled deletes the session without confirmation, which matches R-X3S14, R-XEHXG, R-M0DN7, and R-PAD9D as written.
  Whether a human double tap in practice exceeds close round-trip + frame presentation + row push is unverified. Also
  confirmed: set.rs:2617's confirmed_closed check for chosen is unreachable via normal close_tab settle (lines
  2672-2677) because settle moves chosen to fallback in the same update.
- Decision: Accepted Q7 per-item recommendation (`fix code`: The later fix already blocks Cmd+W until the main terminal
  is genuinely shown on screen, so the existing product rule is coherent; tightening the misleading test description is
  a quick, accurate cleanup unless you want an extra post-close cooldown.) on the 2026-12-12 triage page (submission 1).
  The maintainer requires an actual-complexity gate.
- Completion criteria: If fixing only the test description (fix code): tighten the docstring of
  a_second_cmd_w_while_the_tabs_close_is_in_flight_does_nothing in crates/gui/farhelm-gui/src/terminal/set/tests.rs to
  state it pins the in-flight close window under R-XEHXG (noting R-M0DN7's separate post-settle pre-presentation guard),
  and remove or clarify the unreachable confirmed_closed check in close_shown if not needed. If widening the product
  guarantee (fix spec+code): update R-XEHXG/R-M0DN7/R-PAD9D and TerminalSet to add a post-close debounce or confirmation
  guard after a Cmd+W tab close even once the main terminal is shown. If execution reveals significant complexity the
  plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

#### PR 13: `trailing-cursor-test-real-program.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6), conditional on the test environment. In
  crates/farhelm/tests/e2e/agent_listing_real_stack.rs:704-710,
  retired_cursor_sessions_survive_adoption_without_permitting_new_launches starts the restarted supervisor overriding
  only HOME and SHELL (not clearing/overriding BASH_ENV), and at :875-882 replaces the Cursor command with bare
  `"cursor-agent --model 'user choice'"` through bash -c. Because
  crates/farhelm-supervisor/src/service/core/host_launch.rs:112-120,141-170 intentionally inherits BASH_ENV (per
  CONTRACT/session-creation.md R-C35HY) and supervisor launch prepends the farhelm binary directory to PATH (R-HV33S),
  an inherited BASH_ENV that prepends a vendor bin dir or a sibling `cursor-agent` in the target binary dir would
  resolve before the fixture's `.bash_profile` wrapper and launch the real executable instead of the fake. Notably,
  commit 65877eaec (#5306) added FakeHarness::grok_environment() (crates/farhelm/tests/e2e/structured_launches.rs:39-55)
  specifically to guard Grok tests against both BASH_ENV and a sibling binary, but did not update the Cursor test. Test
  isolation issue only; no product defect.
- Decision: Accepted Q7 per-item recommendation (`fix code`: It is a tiny, zero-risk test-isolation fix that brings the
  Cursor test up to the same bar the Grok Build 2.x test already uses and prevents accidental execution of a real CLI
  during local test runs.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity
  gate.
- Completion criteria: In crates/farhelm/tests/e2e/agent_listing_real_stack.rs
  (retired_cursor_sessions_survive_adoption_without_permitting_new_launches), prevent the plain replacement command from
  resolving a host-installed `cursor-agent`: either quote the fixture's absolute fake `cursor-agent` path (as
  `launch_saved_cursor` does) or sanitize `BASH_ENV` and assert no sibling `cursor-agent` exists next to `farhelm_bin()`
  (matching `FakeHarness::grok_environment()`), while preserving the plain-command basename and argv assertions. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 14: `trailing-mac-tunnel-click-test.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection (no live macOS run).
  `crates/gui/farhelm-gui/src/direct_agent/tests.rs:3963-4016`
  (`cmd_with_another_modifier_opens_the_address_as_printed`) injects synthetic `MouseButton::Left` down/up with
  `Modifiers { control: true, platform: true, .. }` and asserts that Cmd+Control-click opens the URL as printed on a
  Mac. However, `vendor/gpui-pre-macos/src/window.rs:2908-2926,2945-2961` translates any Control+Left mouse down and up
  on macOS into `MouseButton::Right` with `control: false`. Because
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:2665-2685` only listens for `MouseButton::Left`, a real Mac delivers
  a secondary click that leaves the link inert rather than opening it locally. `direct_agent/CONTRACT.md` R-99F5K (lines
  74, 212-213) also says "any other click opens it as printed", without qualifying primary clicks. Not covered by
  `plans/queue/link-and-tunnel-consent.md` (PR 06 handles Control changing mid-click across separate gestures, not this
  test's Cmd+Control assertion or R-99F5K wording), `BUGS.md`, or `review_feedback_queue/FILTER.md`.
- Decision: Accepted Q7 per-item recommendation (`fix code`: Fixing the test takes only a few lines and stops the suite
  from documenting false macOS behavior, while Farhelm's general spec-reading principle already makes "click" mean
  primary click without needing a spec edit.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Update
  `crates/gui/farhelm-gui/src/direct_agent/tests.rs::cmd_with_another_modifier_opens_the_address_as_printed` so it tests
  realistic Mac primary modifier clicks (Cmd+Shift, Cmd+Option, Cmd+fn) opening as printed, tests a macOS-translated
  secondary click (Right button) staying inert, and covers `tunnels::is_open_gesture` rejecting `control: true` as a
  direct unit assertion instead of claiming Cmd+Control-click opens locally on a Mac. Optionally clarify "any other
  primary click" in `direct_agent/CONTRACT.md` R-99F5K if chosen. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

## Implementation outline and requirement sources

Keep the three requirement sources below distinct during execution and review:

1. **Maintainer requests and settled decisions:** The verbatim `TRIAGE_OUTCOMES.md` entries and 2026-12-13 planning
   decisions in `## Decisions already made`, plus the approved rule texts in `## Spec compliance`. Only the maintainer
   (or a `## Decisions` entry added later) may relax or reverse these.
2. **Binding repository constraints:** `AGENTS.md` (especially "The live install is off-limits", "Sharing the machine
   with other agents", "Code rules", "Conventional Commits", "Changelog fragments", and "Tests and validation"),
   `plans/AGENTS.md`, `plans/.agents/executing.md`, `plans/.agents/outside-files.md`,
   `review_feedback_queue/.agents/execute-outcomes.md`, `.agents/spec-compliance-review.md`, `.agents/validation.md`,
   `.agents/test-evidence.md`, `.agents/test-authoring.md` (whenever changing tests or fixtures), and every applicable
   module spec in `## Spec compliance`.
3. **Planner-proposed implementation outline (below):** Repository-grounded guidance from the fresh-context planning
   scope review, identifying existing mechanisms to reuse, traps to avoid, and stack ordering. The executor may replace
   or simplify planner-proposed mechanics when a smaller coherent design still satisfies all maintainer decisions and
   binding constraints (logging consequential choices as `DECISION`).

### Planner-proposed outline and reuse guidance

The 14-PR stack is well-scoped with no new subsystems or unresolved product forks, but several targeted simplifications
and reuse opportunities avoid unnecessary API widening, harness duplication, and execution detours: keep PR 08
in-process via `handlers.rs::ask` + `LaunchSpec` instead of widening `pub(crate)`
`SupervisorClient::restart_session_with_hook_setup`; in PR 13 either quote the absolute fake `cursor-agent` path (3
lines) or extract a shared `FakeHarness::login_shell_environment` helper instead of copying `grok_environment`; in PR 05
mutate the created session's launch in test setup and fold optional dangling-symlink coverage into the existing
`Transcript` enum; in PR 10 seed a custom agent via `CollectionChanges` rather than duplicating the 300-line lifecycle
test; skip PR 14's optional `CONTRACT.md` edit so all 14 PRs stay spec-free; and reconcile PR 02's `ControlPath="..."`
flag format and PR 12's `set.rs:2617` cleanup item with `outcomes.md`.

PR 01: Extend `parse_log_line` in `crates/farhelm-supervisor/src/hook_report.rs:585-602` (reusing its trailing-pair
split for `"write-failed"` and validated prefix split for `"bad-payload"` subagent-report/agent-id-not-a-string lines);
add unit tests beside line 806; update `antigravity_hook_writes_json_on_early_exit_and_write_failure` in
`crates/farhelm/tests/e2e/hook_identity.rs:2598`. PR 02: In `crates/farhelm-helm/src/provisioning.rs:8231-8237`, assert
`confirmed_access.control_socket(root.path(), SharedConnection::Provisioning)` differs from `original_access` and
appears in `ssh-options` as `ControlPath="<socket>"` (matching `crates/farhelm-helm/src/ssh/tailscale.rs:1142`;
`ssh_sign_in.rs:188-189` uses `-o ControlPath=...`, not `-S`). PR 03: In
`crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs:382-383`, push a non-changing update using existing
`SessionBuilder::activity` (`session_list/tests.rs:177`) and `push`, asserting `drawn(cx, MENU_ID)` stays true before
the lifecycle-changing push. PR 04: In `crates/farhelm-helm/src/agent_requests.rs:17653-17739`, add a second approval
round reusing `h`, `origin`, `await_card`, `host_add_answer`, and `HelmAgentRequests::for_state(&h.state)` that approves
with `tailscale: true` (HTTP 204) and asserts `AgentReply::HostAddAccepted { tailscale: true, .. }`. PR 05: In
`crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs`, reuse
`claude_session(&state, Transcript::Missing, ...)` and mutate `entry.info.launch` (where `restart_session_named` reads
`executable_launch` at `core.rs:13127`) to fail `fresh_restart_argv` without adding any bypass seam to
`create_session`/`validate_restart_with`; optionally add `Transcript::DanglingSymlink` to the existing `Transcript` enum
and test it inside `a_transcript_that_is_not_a_file_still_resumes` (using `symlink_metadata()` in line 217's premise
check). PR 06: In `crates/farhelm-proto/src/ntfy.rs` beside line 650, add a unit test covering
`Settings::sends_blocked_alerts()`; if also adding the optional helm master-off check in
`crates/farhelm-helm/src/ntfy_tests.rs:1010`, reuse `stand_in` by saving `enabled = false`, enqueuing blocked, then
re-enabling and enqueuing a second alert. PR 07: In `crates/farhelm-helm/src/ntfy_tests.rs:643`
(`custom_criteria_save_keep_reset_and_refuse`), assert `store.ntfy_config().await.unwrap() == kept` immediately after
the over-cap `SaveError::Invalid` refusal. PR 08: Add an in-process supervisor test using `handlers.rs::ask` with
`ControlMsg::RestartSession { extra_instructions: Some(...), .. }` and `LaunchSpec` inspection (as in
`claude_restart.rs::spec_of`), avoiding widening `pub(crate)` `SupervisorClient::restart_session_with_hook_setup`
(`crates/farhelm-helm/src/client.rs:3824`) or duplicating the e2e hook-execution test in `hook_identity.rs:2897`. PR 09:
Extend `a_close_waits_for_a_credential_delete` (or add a sibling) in
`crates/gui/farhelm-gui/src/settings/credential_tests.rs:224` reusing `open_rail`, `show_credentials`, `press`,
`one_command`, `keys("escape")`, `helm.reply(delete, 409, ...)`, and asserting `any_open`, `drawn("credential-editor")`,
`label_of("credential-error")`, and `!drawn("prompt")`. PR 10: In `crates/gui/farhelm-gui/src/settings/tests.rs`, fix
the stale comment at line 633, add a small local helper seeding a registered custom agent via `CollectionChanges` +
opening its page (avoiding replaying the 300-line lifecycle test), and add reply-before-push close, refused-Delete
close, and kept-open post-Delete navigation tests. PR 11: In `crates/gui/farhelm-gui/src/settings/tensorlake_tests.rs`
under `// ---- Closing while work is out ----` (beside line 363), reuse `open_rail`, `show_tensorlake`, `account`,
`leftover_list`, `fill`, `reach`, `keys`, and `label_of` to add close-wait tests for `tensorlake-key-clear` (typed key +
200 closes without prompt) and `tensorlake-key-test` (error reply keeps Settings open showing outcome without prompt).
PR 12: Tighten the docstring of `a_second_cmd_w_while_the_tabs_close_is_in_flight_does_nothing`
(`crates/gui/farhelm-gui/src/terminal/set/tests.rs:4265-4269`) to pin R-XEHXG's in-flight window (noting R-M0DN7
separately), and remove or add a 1-line defensive comment on unreachable `this.confirmed_closed.contains(&id)` in
`crates/gui/farhelm-gui/src/terminal/set.rs:2617`. PR 13: In `crates/farhelm/tests/e2e/agent_listing_real_stack.rs`
(`retired_cursor_sessions_survive_adoption_without_permitting_new_launches`), prefer quoting
`fixture.bin.path().join("cursor-agent")` at line 875 (matching `launch_saved_cursor`), or extract
`FakeHarness::login_shell_environment(&self, binary_name: &str)` in `structured_launches.rs:39` shared with
`grok_environment()` rather than copying `grok_environment()`'s 15-line `BASH_ENV` + sibling guard. PR 14: In
`crates/gui/farhelm-gui/src/direct_agent/tests.rs:3963-4016`, test Cmd+Shift/Cmd+Option/Cmd+fn primary clicks opening as
printed, test `MouseButton::Right` staying inert, and assert
`crate::terminal::tunnels::is_open_gesture(Modifiers { control: true, ..cmd() }, Platform::Mac) == false`; skip the
optional `direct_agent/CONTRACT.md` edit so all 14 PRs stay spec-free.

## Scope reassessment

Before implementing any substantial departure from the planner-proposed outline — for example a new parser, registry,
recovery protocol, compatibility layer, a new mechanism duplicating an existing one, or an unplanned generalization —
run a fresh-context review at your own model and effort with this exact charter:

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

Supply the maintainer's request and settled decisions, this outline, the current diff, and the proposed departure (what
changed, why it is necessary, and which simpler alternative was ruled out). A close reuse-versus-duplication call that
planning did not foresee is a routine fork when every option stays within agreed scope: decide it after reassessment and
log it as `DECISION`. Repeated corrective reviews of the same component also require reassessing its necessity before
another repair round. Reuse an existing review checkpoint where it can answer this question rather than adding extra
swarms. Give any same-model sub-agents bounded units within the outline; unapproved new mechanisms are outside their
task, and if discovered mid-unit they must leave that part unimplemented and report the dependency honestly.

## Checkout check

Your first action is to confirm that the nearest Git worktree or jj workspace containing your working directory (a
`.git` file counts as well as a `.git` directory; never walk past it to an enclosing checkout) has a remote pointing to
`scode/farhelm` on GitHub (SSH or HTTPS, with or without `.git`). If it does not, stop before the resume protocol, write
nothing (not even a log), and report the wrong checkout. Every project file path in this goal file is relative to the
root of the checkout you are running in.

## Resume protocol

Right after the checkout check (and after claiming the plan and reading the freshly fetched plan file from `main@origin`
with any `## Decisions`), obtain this plan's record directory with `cargo xtask records path plan/core-regression-tests`
(`plans/.agents/outside-files.md`, "Files outside the repository"). Its `log.md` is this plan's working log — never
create a log file beside the checkout. Invoke the `agent-resumeable` skill on that `log.md` path. If `log.md` already
exists or open `plan/core-regression-tests/*` PRs exist on GitHub, read the entire log, all open
`plan/core-regression-tests/*` PRs, and any `## Decisions` section on `main@origin`, cross-check against GitHub (GitHub
is authoritative for what was pushed), and complete the resume check per `plans/.agents/executing.md`, "Executing one
plan", step 7 before doing new work. If neither exists, this is a fresh start.

## Execution mode

**No-workhorse mode** (explicit maintainer choice on 2026-12-13). Do not send any unit of your own decomposition to a
weaker model or lower effort than your own. Invoking, loading, or following `scode-galaxy-brain` or
`scode-model-routing` is forbidden at any point; if `scode-galaxy-brain` is already active when this run starts, this
explicit choice is the maintainer's instruction to stop it.

Same-model, same-effort sub-agents are allowed whenever they are likely to finish the work sooner without costing
quality, at your judgment (running concurrent writers in separate worktrees or jj workspaces and merging results back if
needed; you still own the `jjstack` stack and every PR). The required sub-agents listed in `plans/AGENTS.md`,
"Sub-agents this file requires" — the resume check, the cold reads of Blocked questions and reports, and the mandatory
spec-compliance reviews — are exempt from any delegation restriction and run as fresh-context, read-only native
sub-agents at your own model. The per-PR review gate below runs at its demanded model and effort, and scope reassessment
runs at your own model and effort. When a demanded model is not available natively, launch it via
`scode-harness-shellout`.

## PR discipline

- Follow the `jjstack` skill and `plans/.agents/executing.md`, "Executing one plan". Build a single linear stack based
  on `main@origin` (or on this plan's own open `plan/core-regression-tests/*` PRs when resuming, after a careful rebase
  onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/core-regression-tests/<nn>-<short-name>` (for example `plan/core-regression-tests/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/core-regression-tests/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/core-regression-tests executor -m 'push <bookmark>'`), then push the
  bookmark, and log the pushed commit ID in `plan/core-regression-tests`'s `log.md` (`plans/.agents/executing.md`, step
  9).
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/validation.md`, `.agents/test-evidence.md`, and `.agents/test-authoring.md` when touching tests or fixtures).
  Note that `## Release note` below is for release curation, not a substitute for per-PR changelog fragments
  (`plans/.agents/executing.md`, step 8).
- Record each PR's jj change ID and bookmark in its graduated `TRIAGE_OUTCOMES_ARCHIVE.md` entry before creating the PR,
  then backfill the draft PR URL into the same commit and re-push via `jjstack amend`.

## Review gate

Before finishing any PR in the stack, run an independent review as an explicit demand: a **single fresh-context Opus 5.5
agent at high effort** (no skill, no swarm) with this complete general charter: review the PR's changes for general
correctness (bugs, unhandled cases, broken invariants, wrong behavior against the goal's acceptance criteria), design
(whether the shape of the change fits the codebase and the goal, and whether a simpler shape would), and idiomatic code
for the languages involved; report findings to a named file in the executor's scratch directory, most severe first, with
the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Launch the reviewer natively if Opus 5.5 at high effort is available as a native sub-agent, otherwise through
`scode-harness-shellout` (never hardcode a CLI command here; follow that skill's harness files). Give the reviewer the
full charter above, the repo root resolved at run time, the commit range or bookmark to review, the relevant acceptance
criteria (and `.agents/test-authoring.md` verbatim when the PR changes tests or fixtures), and a private findings file
path in your scratch directory. Address what it finds before moving on.

## Resource watchdog

Right after the resume protocol and before any delegation, start the `scode-build-goal` resource watchdog
(`scripts/watchdog` inside the `scode-build-goal` skill directory, resolved via `realpath` at run time; requires `deno`)
per `scode-build-goal`, "Resource watchdog" and `plans/.agents/outside-files.md`, "Files outside the repository".

- **Status file:** `farhelm-plan-core-regression-tests-watchdog.json` in the parent directory of the executing checkout
  (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/core-regression-tests` record directory.
- **Watched paths (`--path`):** the executing checkout root, your home directory, the system temp directory (`/tmp`),
  the directory holding the status file, your session scratch directory, and any worktree or build directory later
  created on another filesystem (restart the sampler with it added). Sampling interval: 60 seconds; default alert
  thresholds.
- **Verification and operation:** Verify the mechanism first on throwaway status files in your scratch directory
  (`--interval 5`, `--synthetic-alert`, killed pid, `--stall-after 2`), then stop the throwaway runs. Arm observer
  first, then sampler (Claude Code Monitor tools at 30-minute timeout, Codex `skillette-codex-wake-on-exit`, or plain
  background fallback if neither mechanism is available or verification fails). Run `watchdog check --status <file>`
  before every new workload launch and at natural boundaries. On `ALERT`, `WORSE`, `STALE`, or `ERROR`, pause new
  launches immediately and reclaim owned worktrees/caches or restart a dead/hung sampler before resuming. Record monitor
  handles, watched paths, and delivery mode in `log.md`, reconcile any fresh earlier sampler on resume, and stop owned
  monitors when done.

## Decision logging

Log major design and implementation decisions in `plan/core-regression-tests`'s `log.md` as they happen with a scannable
`DECISION` label and the alternatives considered, especially choices that could reasonably have gone another way.

## Unattended fallback

This plan runs unattended. Never ask the maintainer anything in conversation: no direct questions, no harness question
tool prompts, no offers of extra work, and no turns left waiting for confirmation (`plans/AGENTS.md`, "Unattended means
no questions").

- **Routine implementation forks** within the agreed scope, settled decisions, and module specs are yours to decide:
  pick the simplest option that fits, log it as `DECISION`, and keep going. Remove unnecessary planner-invented
  machinery when the requested behavior and repository constraints still hold.
- **Decisions only the maintainer can make** — a material scope expansion, a weakened guarantee, an omitted required
  behavior, an unlisted product-rule or approval-gated rule change, a rebase conflict needing a design choice, or an
  unexpectedly complex fix that trips the execution complexity gate — must **block** per `plans/.agents/executing.md`,
  "Executing one plan", step 10: push consistent work, write a clear maintainer-facing question (cold-read by a
  sub-agent for completeness and public-repo hygiene), push records, run `queue block`, and close. Never log a required
  authorization as a `DECISION`.
- **Notes and possible follow-ups** are never questions or blocks: record them as statements in the closing report
  (`plans/.agents/executing.md`, step 11).

## Done criterion

This goal is done when the linear stack of open draft `plan/core-regression-tests/*` PRs (open, not ready, not merged)
covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/agent-cli-launch.md CONTRACT/agent-integration.md CONTRACT/harness-custom.md CONTRACT/notifications-alerts.md CONTRACT/session-creation.md CONTRACT/session-list.md CONTRACT/settings-and-preferences.md crates/farhelm-helm/src/agent_requests.rs crates/farhelm-helm/src/ntfy.rs crates/farhelm-helm/src/ntfy_tests.rs crates/farhelm-helm/src/provisioning.rs crates/farhelm-helm/src/provisioning/setup_sign_in.rs crates/farhelm-helm/src/sessions_tests.rs crates/farhelm-helm/src/ssh/tailscale.rs crates/farhelm-proto/src/ntfy.rs crates/farhelm-supervisor/src/hook_report.rs crates/farhelm-supervisor/src/service/capture/CONTRACT.md crates/farhelm-supervisor/src/service/core.rs crates/farhelm-supervisor/src/service/core/INTERNALS.md crates/farhelm-supervisor/src/service/core/host_launch.rs crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs crates/farhelm/src/hook.rs crates/farhelm/tests/e2e/agent_listing_real_stack.rs crates/farhelm/tests/e2e/hook_identity.rs crates/farhelm/tests/e2e/structured_launches.rs crates/gui/farhelm-gui/src/direct_agent/tests.rs crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/session_list/context_menu_tests.rs crates/gui/farhelm-gui/src/settings/INTERNALS.md crates/gui/farhelm-gui/src/settings/credential_tests.rs crates/gui/farhelm-gui/src/settings/credentials/editor.rs crates/gui/farhelm-gui/src/settings/custom_agents.rs crates/gui/farhelm-gui/src/settings/tensorlake_key.rs crates/gui/farhelm-gui/src/settings/tests.rs crates/gui/farhelm-gui/src/terminal/set/tests.rs
```

### Must honor

- R-RJVZX (INTERNALS.md): Hook log parsing and assertions stay aligned with the non-injectable hook log format.
- R-0GZCQ (CONTRACT/global.md): Refused credential Delete, custom-agent Delete, and Tensorlake key Test keep Settings
  open and surface the error.
- R-765KA (CONTRACT/global.md): General click statements in tunnel/link rules mean ordinary primary clicks on macOS.
- R-HG9BC (CONTRACT/hosts-connection.md): Tailscale uninstall verifies and pins the confirmed peer access throughout the
  run, including sign-in.
- R-KAS2T (CONTRACT/hosts-connection.md): Tailscale host opt-in (tailscale: true) works through farhelm agent host add
  approval.
- R-HMDVC (crates/farhelm-helm/src/provisioning/CONTRACT.md): Confirmed Tailscale uninstall uses the confirmation access
  provisioning socket for sign-in and every removal step.
- R-0NXFM (crates/farhelm-helm/src/client/CONTRACT.md): Provisioning uses its dedicated SharedConnection::Provisioning
  SSH master.
- R-4B4CD (crates/farhelm-helm/src/client/CONTRACT.md): Tailscale SSH boundaries verify host keys against the pinned
  private snapshot.
- R-8MSQJ (crates/farhelm-helm/src/client/INTERNALS.md): Tailscale supervisor and provisioning masters use distinct
  pinned names and trust snapshots.
- R-NT5TW (crates/farhelm-helm/src/client/INTERNALS.md): Tailscale masters live in the pinned private OS-allocated
  socket directory.
- R-3VDST (CONTRACT/session-list.md): Right-pressing a marked row with two or more marks opens the combined bulk menu,
  staying open across non-changing pushes.
- R-PC5WR (CONTRACT/session-list.md): An open row or marked menu holds list order and survives non-changing refreshes.
- R-M0M1Z (CONTRACT/agent-cli-launch.md): Agent host add supports Tailscale opt-in and refuses unacceptable Tailscale
  destinations before any card.
- R-B5TAA (CONTRACT/agent-cli-launch.md): An Allow pairing Tailscale with an unacceptable destination is refused while
  the request keeps waiting.
- R-BMVF5 (CONTRACT/agent-cli-launch.md): Only an accepted Allow starts host discovery with the user's edited
  destination and Tailscale choice.
- R-5VGK6 (CONTRACT/agent-cli-launch.md): Agent host add reports the user's approved destination and Tailscale choice as
  accepted on Allow.
- R-P0GA9 (CONTRACT/agent-cli-launch.md): Agent host add always requires a direct Allow from the user.
- R-11H1F (crates/farhelm-helm/src/agent_requests/CONTRACT.md): HostAdd uses its own direct-Allow approval tag and
  HostAddAccepted reply.
- R-DS99D (crates/farhelm-helm/src/agent_requests/CONTRACT.md): HostAdd Allow answers carry and validate destination and
  Tailscale choice.
- R-H4KCC (crates/farhelm-helm/src/agent_requests/CONTRACT.md): HostAdd Allow returns HTTP 204 only after the waiting
  handler takes it and passes its final origin check.
- R-WBKFM (crates/farhelm-helm/src/agent_requests/CONTRACT.md): The Tailscale bit travels on HostAdd request, card,
  answer, and HostAddAccepted reply.
- R-1PKY9 (crates/farhelm-helm/src/agent_requests/CONTRACT.md): The user's Tailscale choice on Allow wins and is
  reported in HostAddAccepted.
- R-8BN70 (crates/farhelm-helm/src/agent_requests/INTERNALS.md): The helm validates Tailscale destinations both at parse
  time and on Allow before taking the entry.
- R-BA5NJ (CONTRACT/agent-cli-launch.md): Retired --agent cursor launches remain refused while the Cursor adoption test
  stays isolated from host binaries.
- R-P3M2C (CONTRACT/agent-cli-launch.md): Agent clone refuses sources that selected or declared retired Cursor.
- R-89YGK (CONTRACT/agent-cli-core.md): Inherited spawn refuses sessions that selected or declared retired Cursor.
- R-MDN9D (crates/farhelm-helm/src/launches/CONTRACT.md): Template saves refuse fields selecting or declaring retired
  Cursor.
- R-QWZHF (crates/farhelm-helm/src/launches/CONTRACT.md): Agent template writes fail the save check when a merged
  template still selects or declares Cursor.
- R-0880Z (CONTRACT/notifications-alerts.md): Blocked ntfy alerts send only when the master switch, Agent is blocked
  switch, and topic are all set.
- R-WDN9G (CONTRACT/notifications-alerts.md): Enable ntfy alerts, waiting, and blocked switches gate their respective
  alerts independently.
- R-P9EN0 (CONTRACT/notifications-alerts.md): Blocked reports mark the session blocked regardless of ntfy alert switch
  settings.
- R-AW5H3 (crates/farhelm-helm/src/notices/INTERNALS.md): The ntfy sender drops blocked alerts unless master switch,
  blocked switch, and topic are all set.
- R-8BSR6 (CONTRACT/notifications-alerts.md): Blocked agents and ntfy alerts share one form and one Save.
- R-FN3SH (CONTRACT/notifications-alerts.md): Refused ntfy saves report inline and leave stored settings unchanged.
- R-QC9C7 (crates/farhelm-helm/src/notices/CONTRACT.md): ntfy settings are saved atomically in their own singleton.
- R-8FS5D (crates/farhelm-helm/src/notices/CONTRACT.md): Invalid ntfy saves return fixed refusals without modifying
  saved settings.
- R-8X42V (crates/farhelm-helm/src/notices/CONTRACT.md): Blocked-agent instructions follow ask_agents_when_blocked on
  Restart as well as create.
- R-CQFT2 (CONTRACT/environments-credentials.md): Credential Delete is refused while a recipe or ordinary SSH host uses
  the credential.
- R-RW2E7 (CONTRACT/environments-credentials.md): The credential editor shows refusal errors in place without closing
  Settings.
- R-TG092 (crates/farhelm-helm/src/credentials/CONTRACT.md): Credential DELETE refuses in-use entries with 409 without
  deleting them.
- R-K187S (crates/farhelm-helm/src/credentials/CONTRACT.md): Reference checks inside the delete transaction protect
  in-use credentials from deletion.
- R-128QJ (crates/farhelm-helm/src/launches/CONTRACT.md): Custom-agent CRUD updates Collection::CustomAgents and
  surfaces Delete refusals without closing Settings.
- R-6XCCZ (crates/farhelm-helm/src/ui_channel/CONTRACT.md): The helm pushes collection changes before command replies
  while GUI Delete tests cover both push-first and reply-first arrival.
- R-QAZZH (CONTRACT/tensorlake-hosts.md): Tensorlake key Clear removes the stored key and empties the typed field before
  a waiting close settles.
- R-DHQA5 (CONTRACT/tensorlake-hosts.md): Tensorlake key Test reports refusal errors inline and keeps Settings open when
  a close is waiting.
- R-RAVMJ (CONTRACT/tensorlake-hosts.md): The Tensorlake API key remains write-only shared helm configuration.
- R-YX7JW (CONTRACT/environments-credentials.md): Credentials embeds the shared Tensorlake API key form with Save, Test,
  and Clear.
- R-1TKV9 (CONTRACT/environments-credentials.md): Tensorlake key Save and Clear update metadata across both forms while
  keeping drafts separate.
- R-RKQ1M (crates/farhelm-helm/src/tensorlake/CONTRACT.md): Tensorlake account save/clear updates only the requested
  fields atomically.
- R-Z2Z2D (crates/farhelm-helm/src/tensorlake/CONTRACT.md): POST /api/tensorlake/test reports 400/502 failures cleanly
  without leaking secrets.
- R-MSEN9 (CONTRACT/destructive-consent.md): Tab Close applies only to the tab on screen at the press.
- R-9BG71 (CONTRACT/destructive-consent.md): Destructive preconditions keep tab Close from falling through to an
  unintended session Delete.
- R-CR7XB (CONTRACT/destructive-consent.md): Skip session confirmations never lets a Cmd+W during an in-flight tab close
  or before main-terminal presentation delete the session.
- R-EAST9 (CONTRACT/open-url-and-tunnels.md): On macOS, Cmd-click alone tunnels a remote loopback link while other
  primary clicks open it locally.
- R-6D18Q (CONTRACT/open-url-and-tunnels.md): Plain primary clicks on printed links open directly locally while
  Cmd-click tunnels route through the embedded helm.
- R-RN9SB (CONTRACT/open-url-and-tunnels.md): Tunnel offers remain scoped to remote loopback and wildcard addresses.
- R-QDBET (INTERNALS.md): Keep all code and tests in Rust/tokio in the single workspace.
- R-5HAG9 (INTERNALS.md): Keep the GPUI desktop app free of non-Rust runtime code.
- R-48XTJ (INTERNALS.md): Add no per-harness or per-provider branching in shared code.
- R-RJVZX (INTERNALS.md): Preserve log-line sanitization and escaping for session IDs and hook-log values.
- R-7NVTN (INTERNALS.md): Introduce no startup sweeps or inter-process locking.
- R-765KA (CONTRACT/global.md): Keep general product wording intact where ordinary operation already governs (PR 14).
- R-0GZCQ (CONTRACT/global.md): Preserve visible error surfacing and never close Settings on a failed save, delete, or
  test (PRs 07, 09-11).
- R-C3KTG (crates/INTERNALS.md): Keep GUI crates free of dependencies on the helm crate.
- R-07KG1 (crates/INTERNALS.md): Keep GUI-to-helm communication strictly over the wire APIs.
- R-8F135 (crates/INTERNALS.md): Keep helm and supervisor decoupled over the wire outside tests.
- R-B7SE2 (crates/INTERNALS.md): Keep test state in farhelm-teststate owned run directories.
- R-TPVZ8 (crates/INTERNALS.md): Exercise real terminal hosts in supervisor/e2e integration tests.
- R-WKWRY (crates/INTERNALS.md): Keep cargo clippy --all-targets -- -D warnings green.
- R-5MTN3 (crates/farhelm-proto/CONTRACT.md): Keep shared ntfy wire types defined once in farhelm-proto (PR 06).
- R-PAD9D (CONTRACT/sessions-delete.md): Keep single-session Delete confirmation for sessions with open tabs unchanged
  (PR 12).
- R-75ND8 (CONTRACT/sessions-restart.md): Preserve Restart resuming the session's own conversation (PR 05).
- R-3XDE5 (CONTRACT/sessions-restart.md): Preserve Restart availability rules and missing-transcript exception (PR 05).
- R-KFY26 (CONTRACT/sessions-restart.md): Preserve Claude missing-transcript fresh-start rule and its R-3NW63
  invalid-start-command exception (PR 05).
- R-8DKG3 (CONTRACT/sessions-restart.md): Preserve Claude existence-only transcript check that never refuses, withdraws,
  or notifies (PR 05).
- R-NWSAY (CONTRACT/sessions-restart.md): Never fake Resume or turn a valid Resume into a fresh start outside R-KFY26
  (PR 05).
- R-C35HY (CONTRACT/session-creation.md): Preserve production Bash BASH_ENV inheritance while isolating the Cursor e2e
  test (PR 13).
- R-HV33S (CONTRACT/session-creation.md): Preserve Farhelm binary directory precedence on session PATH (PR 13).
- R-06JRG (CONTRACT/session-creation.md): Preserve SSH-and-type session environment behavior (PR 13).
- R-A2BX8 (SHARED/running-sessions.md): Preserve cross-version compatibility of session-held hook command lines (PR 08).
- R-9GJ9F (SHARED/running-sessions.md): Keep injected hook command lines accepted across versions (PR 08).
- R-6W088 (SHARED/running-sessions.md): Preserve Cursor launch retirement exception (PR 13).
- R-EM332 (CONTRACT/agent-integration.md): Keep launch-attached hooks invisible on success and failure (PR 01).
- R-Z9T8Q (CONTRACT/agent-integration.md): Keep failing hook diagnostics silent and written to Farhelm's state directory
  (PR 01).
- R-ANJE2 (CONTRACT/agent-integration.md): Preserve the one-line instructions pointer and trailing blocked-agent
  instruction (PR 08).
- R-035YF (CONTRACT/agent-integration.md): Preserve FARHELM_AGENT_INSTRUCTIONS default-on and opt-out behavior (PR 08).
- R-WZ1M0 (CONTRACT/agent-integration.md): Preserve blocked-agent instruction delivery on start and Restart (PR 08).
- R-MS2CB (CONTRACT/agent-integration.md): Preserve blocked-agent instruction framing (PR 08).
- R-ZVSZZ (CONTRACT/agent-integration.md): Preserve stored custom vs default blocked-criteria choice on refused saves
  (PR 07).
- R-2353K (CONTRACT/agent-integration.md): Keep FARHELM_AGENT_INSTRUCTIONS=off withholding blocked-agent instructions
  (PR 08).
- R-ZWYMS (CONTRACT/agent-integration.md): Preserve blocked-agent setting taking effect on next start or Restart without
  storing on the session (PR 08).
- R-2DFP2 (CONTRACT/durability-and-upgrades.md): Preserve retired Cursor interrupted-session behavior (PR 13).
- R-A9FF3 (crates/farhelm-supervisor/INTERNALS.md): Keep hook diagnostics under <state_dir>/hook-log/<session>.log (PR
  01).
- R-FEZ5T (crates/farhelm-supervisor/src/service/capture/CONTRACT.md): Preserve private report-file storage and ancestry
  checks (PR 01).
- R-NMAB1 (crates/farhelm-supervisor/src/service/capture/CONTRACT.md): Preserve fixed report slot layout (PR 01).
- R-1Q22S (crates/farhelm-supervisor/src/service/capture/CONTRACT.md): Preserve closed vendor discriminator gating (PR
  01).
- R-HP63B (crates/farhelm-supervisor/src/service/capture/CONTRACT.md): Preserve versioned report file format (PR 01).
- R-P6AC4 (crates/farhelm-supervisor/src/service/capture/CONTRACT.md): Preserve --extra-instructions and hook command
  line surface across versions (PR 08).
- R-6K6BY (crates/farhelm-supervisor/src/service/capture/CONTRACT.md): Preserve extra_instructions delivery on
  CreateSession and RestartSession without storing or fingerprinting it (PR 08).
- R-RGS9M (crates/farhelm-supervisor/src/service/capture/INTERNALS.md): Preserve structured acked/refused/written
  verdict line parsing alongside write-failed/bad-payload identity parsing (PR 01).
- R-8WV94 (crates/farhelm-supervisor/src/service/capture/INTERNALS.md): Preserve --announce printing the pointer line
  after writing the report (PR 08).
- R-E8CAF (crates/farhelm-supervisor/src/service/capture/INTERNALS.md): Preserve --extra-instructions delivery on
  Claude/Codex/Muse start hooks after the pointer (PR 08).
- R-4YEEQ (crates/farhelm-supervisor/src/service/capture/INTERNALS.md): Preserve FARHELM_AGENT_INSTRUCTIONS startup-read
  seam (PR 08).
- R-T4TAR (crates/farhelm-supervisor/src/service/capture/INTERNALS.md): Keep hooks and instructions switches independent
  (PR 08).
- R-6G6MQ (crates/farhelm-supervisor/src/launch/CONTRACT.md): Preserve non-login non-interactive bash -c execution for
  command launches (PR 13).
- R-V1J5W (crates/farhelm-supervisor/src/launch/CONTRACT.md): Preserve production BASH_ENV and exported-function
  behavior in bash -c (PR 13).
- R-3RSJY (CONTRACT/harness-claude.md): Preserve sub-agent marker refusal in Claude hooks (PR 01).
- R-F3C0Y (CONTRACT/harness-claude.md): Preserve read-free existence-only Claude transcript check at Restart (PR 05).
- R-JB9SF (crates/farhelm-supervisor/src/service/core/CONTRACT.md): Preserve plain Restart conversation resumption and
  R-3NW63 fallback (PR 05).
- R-JVJKA (crates/farhelm-supervisor/src/service/core/CONTRACT.md): Preserve Claude transcript filesystem assumptions
  (PR 05).
- R-A91E5 (crates/farhelm-supervisor/src/service/core/INTERNALS.md): Keep supervisor unit tests needing real terminals
  on real hosts (PRs 05, 08).
- R-JYCGP (crates/farhelm-supervisor/src/service/core/INTERNALS.md): Bind conversations in restart-mechanics tests via
  record_conversation_for_test (PRs 05, 08).
- R-0ZB62 (crates/farhelm-supervisor/src/service/core/INTERNALS.md): Preserve pre-stop preparation of both resume and
  start commands for Claude Restart (PR 05).
- R-3NW63 (crates/farhelm-supervisor/src/service/core/INTERNALS.md): Preserve unchecked resume with warning when
  Claude's start command fails pre-stop checks (PR 05).
- R-31KTP (crates/farhelm-supervisor/src/service/core/INTERNALS.md): Preserve post-stop timing of Claude's saved-or-not
  transcript check (PR 05).
- R-K0Y45 (crates/farhelm-supervisor/src/service/core/INTERNALS.md): Preserve no-follow non-blocking open of Claude's
  transcript where only not-found starts fresh (PR 05).
- R-WEHG3 (crates/farhelm-supervisor/src/service/core/INTERNALS.md): Preserve LaunchPhase selection without re-sending
  initial prompt on fresh Claude Restart (PR 05).
- R-XV9Y4 (crates/farhelm-supervisor/src/service/core/INTERNALS.md): Preserve capture clearing on fresh Claude Restart
  and restoration on pre-spawn abort (PR 05).
- R-D91AD (crates/farhelm-supervisor/src/service/core/INTERNALS.md): Preserve skipping saved-transcript check for named
  restarts and bare-ID Claude captures (PR 05).
- R-C1KZ2 (crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md): Preserve host child environment layering
  (PR 13).
- R-XB5PP (crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md): Preserve SHELL, PWD, and default PATH
  setup for host children (PR 13).
- R-C9ZH7 (crates/farhelm-supervisor/src/service/core/host_launch/CONTRACT.md): Preserve FARHELM_SESSION_START_PATH
  handling (PR 13).
- R-453WA (CONTRACT/terminal-tabs.md): Preserve close-tab chord behavior and on-screen tab authorization (PR 12).
- R-XEHXG (CONTRACT/terminal-tabs.md): Preserve Cmd+W doing nothing while a shell tab close is in flight and keep cited
  test name a_second_cmd_w_while_the_tabs_close_is_in_flight_does_nothing (PR 12).
- R-M0DN7 (CONTRACT/terminal-tabs.md): Preserve pre-presentation and gone-tab guards for Cmd+W and keep cited test name
  intact (PR 12).
- R-F9MX6 (CONTRACT/terminal-tabs.md): Preserve nearest-left fallback selection after tab close (PR 12).
- R-GWJA3 (CONTRACT/terminal-tabs.md): Preserve focus transfer rules after tab close (PR 12).
- R-KGT1P (CONTRACT/terminal-tabs.md): Preserve tab-switching skip of confirmed-closed tabs (PR 12).
- R-RJVZX (INTERNALS.md): keep session-ID log escaping unchanged while updating parse_log_line in PR 01.
- R-0GZCQ (CONTRACT/global.md): refused Settings Delete/Test and ntfy saves must surface concrete errors and never close
  Settings as though they succeeded.
- R-3EAYV (CONTRACT/global.md): keep Bash command-launch behavior unchanged under PR 13's Cursor test isolation.
- R-765KA (CONTRACT/global.md): PR 14 aligns the Mac tunnel modifier-click test with ordinary primary-click semantics
  without changing R-99F5K's meaning.
- R-NVQND (crates/farhelm/src/hook/CONTRACT.md): keep hook silence, 30 s budget, and atomic report-drop behavior
  unchanged across PR 01 and PR 08.
- R-86WE2 (crates/farhelm/src/hook/CONTRACT.md): keep sub-agent report refusal unchanged while PR 01 parses its
  bad-payload identity pair.
- R-3ZGTQ (crates/farhelm/src/hook/CONTRACT.md): keep Antigravity callback's {}\n stdout reply unchanged in PR 01.
- R-F9NYV (CONTRACT/harness-antigravity.md): keep Antigravity hook {}\n output coverage and preserve enforced_by test
  name antigravity_hook_writes_json_on_early_exit_and_write_failure.
- R-59EY3 (crates/farhelm/src/agent/CONTRACT.md): keep host tailscale listing flag unchanged in PR 04.
- R-W2FDS (crates/farhelm/src/agent/CONTRACT.md): preserve farhelm internal hook --extra-instructions separate-value
  handling tested in PR 08.
- R-EK3W9 (crates/gui/farhelm-gui/src/approvals/CONTRACT.md): preserve HTTP 204 bodiless Allow receipt semantics
  asserted in PR 04.
- R-TJ3KT (CONTRACT/security.md): keep blocked ntfy alerts carrying agent-written reasons gated by master switch,
  blocked switch, and non-empty topic (PR 06).
- R-2805S (CONTRACT/keyboard-focus.md): unrelated session-list updates must not close an open marked context menu (PR
  03).
- R-SH3DN (crates/gui/farhelm-gui/src/layers/CONTRACT.md): keep the marked context menu open while its subject and
  offered actions stay unchanged (PR 03).
- R-NR1D5 (CONTRACT/settings-and-preferences.md): Settings close must wait for in-flight credential Delete, custom-agent
  Delete, and Tensorlake Clear/Test, keeping Settings open on refusal (PRs 09–11).
- R-NS0X3 (CONTRACT/settings-and-preferences.md): clearing a Tensorlake key empties its draft before the waiting close
  checks unsaved forms (PR 11).
- R-X0YPF (CONTRACT/harness-custom.md): preserve custom-agent catalog registration/deletion behavior and enforced_by
  test name creating_and_deleting_a_custom_agent_follows_the_catalog (PR 10).
- R-4EZSC (crates/gui/farhelm-gui/src/settings/INTERNALS.md): waiting close resumes only after a form's follow-up
  updates complete (PRs 09–11).
- R-FCTN5 (crates/gui/farhelm-gui/src/settings/INTERNALS.md): a refusal met while closing keeps Settings open on the
  failing page (PRs 09–11).
- R-0SXH8 (crates/gui/farhelm-gui/src/settings/INTERNALS.md): preserve credential Delete close-wait behavior and
  enforced_by test name a_close_waits_for_a_credential_delete (PR 09).
- R-PEX44 (crates/gui/farhelm-gui/src/settings/INTERNALS.md): keep credential editor waiting for its Delete reply (PR
  09).
- R-6Z0H7 (crates/gui/farhelm-gui/src/settings/INTERNALS.md): keep Tensorlake key drafts and outcomes local to each key
  editor (PR 11).
- R-PWD01 (crates/gui/farhelm-gui/src/settings/INTERNALS.md): keep Clear emptying Tensorlake key state before the
  waiting close resumes (PR 11).
- R-R2Y93 (crates/gui/farhelm-gui/src/settings/CONTRACT.md): keep Tensorlake key Test not rereading the leftover-sandbox
  list (PR 11).
- R-DBKX9 (crates/gui/farhelm-gui/src/layers/CONTRACT.md): keep dialog dismissal hook holding Settings open during
  in-flight work (PRs 09–11).
- R-KB711 (crates/gui/farhelm-gui/src/layers/CONTRACT.md): keep Close and Escape routing through the same dismissal hook
  (PRs 09–11).
- R-X3S14 (CONTRACT/desktop-chrome-and-ui.md): keep Mac Cmd+W closing a shown shell tab rather than deleting the session
  (PR 12).
- R-SSWX3 (CONTRACT/desktop-chrome-and-ui.md): keep Delete shortcut repeat/composition guards intact (PR 12).
- R-DT3YT (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): keep tab-close handlers acting on the drawn snapshot (PR 12).
- R-TS3VJ (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): keep shown_choice presentation gating intact if touching
  TerminalSet::close_shown in PR 12.
- R-2TZ5M (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): keep live tab-presence and closing() checks intact if
  removing the unreachable confirmed_closed check in PR 12, and preserve enforced_by test name
  a_second_cmd_w_while_the_tabs_close_is_in_flight_does_nothing.
- R-WQSFF (CONTRACT/harness-cursor.md): keep Cursor adoption/refusal/plain-command coverage and enforced_by test name
  retired_cursor_sessions_survive_adoption_without_permitting_new_launches (PR 13).
- R-9BQA6 (CONTRACT/harness-cursor.md): keep saved Cursor sessions generic with no hook/capture integration (PR 13).
- R-HPYP7 (CONTRACT/harness-cursor.md): keep Cursor lifecycle refusal coverage in PR 13.
- R-K14V2 (CONTRACT/harness-cursor.md): keep Cursor no-stored-resume-command behavior unchanged (PR 13).
- R-WEVKW (crates/farhelm/INTERNALS.md): sanitize BASH_ENV only on the spawned child supervisor process in PR 13, never
  mutating the test process environment.
- R-Z6HX9 (CONTRACT/direct-agents.md): keep direct-agent Mac loopback Cmd-click tunnel vs plain click opening behavior
  intact (PR 14).
- R-99F5K (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md): keep direct-agent Mac tunnel hover/click contract
  intact and preserve enforced_by test name cmd_with_another_modifier_opens_the_address_as_printed or update enforced_by
  (PR 14).
- R-N05K3 (crates/gui/farhelm-gui/INTERNALS.md): run new/updated in-process GPUI tests on GPUI's seeded deterministic
  scheduler (PRs 03, 09–12, 14).
- R-T7BJX (crates/gui/farhelm-gui/INTERNALS.md): run run_until_parked() outside update_window and render before querying
  in GPUI tests (PRs 03, 09–12, 14).
- R-9CBSD (crates/gui/farhelm-gui/INTERNALS.md): use the shared activated window harness for in-process GPUI tests (PRs
  03, 09–12, 14).
- R-8GH0R (crates/gui/farhelm-gui/src/focus/CONTRACT.md): maintain the per-step focus invariant across all new/updated
  in-process GPUI tests (PRs 03, 09–12, 14).

### Must change

None. No spec rule edits are planned for this plan.

### Planning spec-compliance findings carried into execution

- Manifest honesty: add "harness-antigravity" and "harness-custom" to implements in
  crates/farhelm-supervisor/src/service/capture/CONTRACT.md (capture implements Antigravity transcript/pin admission
  R-RAMF6/R-NEACN and custom-agent ancestry admission R-S5SEF; no-op if head-of-queue spec-manifest-routing lands it
  first).
- Manifest honesty: add "host-operation-waits" to implements in crates/farhelm-helm/src/provisioning/CONTRACT.md
  (provisioning.rs cites R-1QVQG/R-09A25 and CONTRACT/host-operation-waits.md cites three provisioning tests in
  enforced_by; no-op if head-of-queue spec-manifest-routing lands it first).
- Manifest honesty: add "helm-connection" and "hosts-connection" to implements in
  crates/gui/farhelm-gui/src/settings/CONTRACT.md (settings/editing.rs implements R-G9KB0 shown-frame action acceptance
  on Settings footer buttons and settings/checkout_field.rs implements R-MQYRV shared host-scoped checkout folder field;
  no-op if head-of-queue spec-manifest-routing lands it first).

### Concern checklist answers

- **R-3BX7G (supervisor wire):** no — PRs 01–14 only add or tighten tests, fix a hook-log test parser (parse_log_line),
  and optionally remove an unreachable guard in TerminalSet::close_shown; no helm-supervisor wire messages, framing,
  hello, grid/direct-agent streams, or stored launches change.
- **R-6D400 (terminal and agent host wire):** no — no changes to terminal-host, agent-host, client tags, hello
  negotiation, adoption/replay, snapshots, or checkpoints.
- **R-RDJKN (release site and web):** no — no changes to get.farhelm.io, farhelm.io, updates, announcements, or feedback
  endpoints.
- **R-ZM4W8 (persisted state):** no — no schema, file format, state-directory layout, stored-data meaning, or default
  changes (PR 07 only adds a read-back assertion to an existing ntfy refusal test; PRs 09–11 only add Settings
  close-wait tests).
- **R-QMPWJ (running sessions):** no — no changes to what older sessions, resumed conversations, hook commands, or paths
  hand this build (PR 01 only fixes the test parser for already-emitted hook log lines; PR 08 only tests existing
  Restart extra_instructions propagation).
- **R-C5698 (installer and updater layout):** no — no changes to installer, updater, uninstall, release artifacts, or
  Mac bundle layout.
- **Checklist: wire message, protocol version, persisted row/file format, field meaning/default, or snapshot fixture:**
  no — test-only and test-parser changes; no wire format, persisted format, field meaning, default, or snapshot fixture
  changes.
- **Checklist: restart survival of helm/supervisor/desktop app or running session needs after update:** no — no changes
  to restart survival or running-session compatibility (PR 05 and PR 08 only add regression tests for existing restart
  guarantees).
- **Checklist: installer/updater layout, Mac bundle, or release site:** no — untouched.
- **Checklist: CLI surface agents are taught or what an agent sees in its terminal:** no — no CLI verbs, flags, output
  format, or terminal behavior changes (PR 04, PR 08, PR 13 only strengthen tests of existing CLI/agent behavior).
- **Checklist: outbound connection, credential flow, trust decision, or destructive action:** no — no new outbound
  connections, credential flows, trust decisions, or destructive actions; PR 12's optional removal of the unreachable
  confirmed_closed check in TerminalSet::close_shown keeps live closing(...) and shown_choice destructive guards intact.
- **Checklist: per-harness or per-provider branch outside AGENTS.md Code rules places:** no — no per-harness or
  per-provider branches are added in shared production code (parse_log_line handles generic hook-log outcome words
  emitted for all harnesses).

### Execution-time spec-compliance review

Run the mandatory fresh-context spec-compliance review (`.agents/spec-compliance-review.md`, sharded when
`scripts/spec-for` warns) on every PR that edits any spec file (CONTRACT, INTERNALS, product part, `SHARED/` contract,
or manifest) before the push that first carries that edit, and on the whole stack from its base on `main@origin` to its
tip before delivery (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11). If execution uncovers a rule
change not listed under `### Must change` above that needs the maintainer (a root product part rule or an approval-gated
rule), do not edit the rule or work around it — **block** via `queue block` with the rule ID, current text, and proposed
text (`plans/.agents/executing.md`, step 10).

## Release note

No release note needed.
