# Fix user-facing docs, CLI help text, and stale spec citations

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `docs-and-comment-cleanup`
- Dependencies: runs after `plans/queue/spec-text-accuracy.md` (do not start until every listed plan has landed and left
  `plans/queue/INDEX.md`).

## The goal

Execute the 9 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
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

1. PR 01 (`plan/docs-and-comment-cleanup/01-agent-docs-trust-scope`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-agent-docs-trust-scope-installed-hosts.md`
   (`review_feedback_queue/trailing-agent-docs-trust-scope-installed-hosts.md`)
2. PR 02 (`plan/docs-and-comment-cleanup/02-skip-confirmations-help-omits`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-skip-confirmations-help-omits-open-tabs.md`
   (`review_feedback_queue/trailing-skip-confirmations-help-omits-open-tabs.md`)
3. PR 03 (`plan/docs-and-comment-cleanup/03-paste-upload-docs-linux`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-paste-upload-docs-linux-file-copy.md`
   (`review_feedback_queue/trailing-paste-upload-docs-linux-file-copy.md`)
4. PR 04 (`plan/docs-and-comment-cleanup/04-user-visible-text-errors`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-user-visible-text-errors.md` (`review_feedback_queue/trailing-user-visible-text-errors.md`)
5. PR 05 (`plan/docs-and-comment-cleanup/05-stale-open-question-comments`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-stale-open-question-comments.md` (`review_feedback_queue/trailing-stale-open-question-comments.md`)
6. PR 06 (`plan/docs-and-comment-cleanup/06-citation-rewrite-misattributions`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-citation-rewrite-misattributions.md`
   (`review_feedback_queue/trailing-citation-rewrite-misattributions.md`)
7. PR 07 (`plan/docs-and-comment-cleanup/07-subscription-removal-docs-stale`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-subscription-removal-docs-stale.md`
   (`review_feedback_queue/trailing-subscription-removal-docs-stale.md`)
8. PR 08 (`plan/docs-and-comment-cleanup/08-clear-choice-comment`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-clear-choice-comment.md` (`review_feedback_queue/trailing-clear-choice-comment.md`)
9. PR 09 (`plan/docs-and-comment-cleanup/09-ready-order-comment`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-ready-order-comment.md` (`review_feedback_queue/trailing-ready-order-comment.md`)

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
- **Approved product-rule and approval-gated rule edits:** Maintainer approved all 4 proposed rule edit(s) recorded in
  `## Spec compliance` verbatim as shown on the planning questions page.

### Plan-specific settled design and scope decisions (maintainer submission, 2026-12-13)

- **Where should the focus rule record that deleting a sandbox or container starts keyboard focus on Cancel?** Settled
  choice: Keep Cancel as initial focus for deleting sandboxes/containers and add an explicit exception to the
  host-removal focus rule Context: Today, deleting a sandbox or container host starts keyboard focus on Cancel (matching
  shipped code and tests), whereas removing an ordinary host starts focus on the confirming button.
- **Should the template escaping rule be widened in place to cover every template editor text field?** Settled choice:
  Widen the existing rule in place to cover all template editor text fields (smallest edit, keeps existing citations
  intact) Context: The Templates editor already escapes hidden or direction-changing characters in every text field
  (name, session name, command, model, custom flags, and initial prompt), but the rule text only mentions the initial
  prompt field.

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-agent-docs-trust-scope-installed-hosts.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). All five per-agent docs pages still scope the trust switches to "installed
  hosts": website/src/content/docs/docs/agents/codex.md:35, muse.md:42-43, pi.md:14-15, antigravity.md:22, and
  claude.md:17. Meanwhile website/src/content/docs/docs/using/start-a-session.mdx:402 lists "installed hosts and hosts
  you create with **Add host**" as separate groups; CONTRACT/launch-agent-options.md R-DAWVX states "Local hosts, SSH
  hosts and persistent hosts created with Add host follow Settings for workspace trust";
  crates/farhelm-helm/src/workspace_trust.rs:31-37 routes all non-session-owned hosts to HostSettings; and
  crates/gui/farhelm-gui/src/settings/agent_trust.rs:60 (`TRUST_LAUNCHES`) uses the updated wording in the app itself.
- Decision: Accepted Q5 per-item recommendation (`fix code`: Small, straightforward docs edit across five short pages
  that aligns the per-agent guides with the Start a session guide and in-app Settings text.) on the 2026-12-12 triage
  page (submission 1). The maintainer requires an actual-complexity gate. Planning priority (maintainer): queue this
  plan at the head of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Update the workspace-trust wording on
  website/src/content/docs/docs/agents/{codex,muse,pi,antigravity,claude}.md so they match R-DAWVX, Settings → Agents,
  and start-a-session.mdx (stating that the switches apply on local hosts, SSH hosts, and persistent hosts created with
  Add host, or linking clearly to the Workspace trust scope definition). If execution reveals significant complexity the
  plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-skip-confirmations-help-omits-open-tabs.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). crates/gui/farhelm-gui/src/settings/choices.rs:305-307 (tooltip) reads
  "Stop, delete, replace, restart and close terminal tabs on the first click" and lines 357-360 (help) read "Stop,
  delete, replace, restart and close terminal tabs on the first click. YOLO, host and trash confirmations still follow
  their own rules." Both omit the single-session open-tabs Delete exception (CONTRACT/sessions-delete.md R-PAD9D;
  CONTRACT/destructive-consent.md R-CR7XB) and the environment (sandbox/container) Delete exception (R-KZ5JW). The
  omission was noted as known curation context in releasing/changelog.d/terminal-tab-shortcuts.md:15-16. No spec rule
  prescribes the exact Settings help text string.
- Decision: Accepted Q5 per-item recommendation (`fix code`: A small, low-risk copy fix that makes the Settings switch
  match what Farhelm actually does and removes a minor source of user confusion.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate. Planning priority (maintainer): queue this plan at
  the head of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Update the SkipSessionConfirmations help text (and tooltip if needed) in
  crates/gui/farhelm-gui/src/settings/choices.rs so it notes that deleting a single session with open terminal tabs and
  deleting a sandbox or container session still ask for confirmation (matching R-PAD9D, R-CR7XB, and R-KZ5JW). Update
  any matching GUI text assertions. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

#### PR 03: `trailing-paste-upload-docs-linux-file-copy.md`

- Outcome: `fix code`.
- Assessment: Confirmed for the Paste via File Upload clause; partially fixed on main (04a8d5a6). The older paragraph
  the finding noted on lines 74-75 ("On Linux, a file you copy in a file manager pastes as text...") was already removed
  in commit e8e6347b3 (#4744, "docs: refresh the docs through 9d8fe55a"). However,
  website/src/content/docs/docs/using/work-in-a-session.mdx:87-88 still states: "Screenshots and files upload just as
  they do with an ordinary paste, and a file that an ordinary paste on Linux turns into its path is uploaded as that
  path's text." In code, vendor/gpui-pre-linux/src/linux/wayland/clipboard.rs:34-36 (`ReadOrder::Payload`) prioritizes
  `text/uri-list` local files before images and text, and both ordinary paste and Paste via File Upload use
  `read_from_clipboard_payload_async()` + `attachments::classify` (crates/gui/farhelm-gui/src/terminal/attached.rs:1599,
  1627-1635; direct_agent/view.rs:2228). So the remaining clause now dangles after the removed Linux note above it and
  is misleading for Wayland file managers that supply `text/uri-list` (whether all common Linux file managers supply
  `text/uri-list` is not runtime-verified here, only assumed by #4682).
- Decision: Accepted Q5 per-item recommendation (`fix code`: The preceding sentence it referred to was already deleted,
  so removing or clarifying this leftover clause is a one-sentence cleanup that prevents Linux users from expecting a
  path-only text upload when their file will actually be uploaded.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate. Planning priority (maintainer): queue this plan at the head of the
  queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Remove or reword the stale Linux clause in
  website/src/content/docs/docs/using/work-in-a-session.mdx ("and a file that an ordinary paste on Linux turns into its
  path is uploaded as that path's text") so it accurately reflects that copied files upload on Linux just as on macOS
  (optionally noting that a file manager offering only a plain-text path uploads that text). If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-user-visible-text-errors.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6): both bundled sub-items (2 of 2) still hold, and neither is covered by a
  plan, spec exception, bug entry, or filter. (1) p02/f4: scripts/install.sh:1274 still prints "In Farhelm, click ? at
  the top of the sidebar and choose Send feedback" (mirrored in scripts/test-install-sh.sh:1524, 1923, 2049), and
  docs/install_uninstall.md:59 still says "(the gear at the top of the sidebar)", contradicting
  CONTRACT/feedback-announcements-help.md R-QDVED ("The host rail's foot has a ? button below the settings gear") and
  help_menu.rs:3. (2) r02/f4: crates/farhelm/src/main.rs:1403-1404 (`SupervisorCmd::Run`) has doc comment "Run the
  supervisor in the foreground (R-FNKWQ's no-fuss try-it path; systemd wraps this same invocation later)." and lines
  285-295 (`AgentCmd::Rename::title`) have doc comment naming "(R-EGXWB)", `CREATE_FIELD_CAP`, and
  `validate_agent_verb`. Because clap derive turns doc comments into `--help` text (verified from code; `--help` binary
  output not executed here), those internal tokens appear in `farhelm supervisor --help` and
  `farhelm agent rename --help`.
- Decision: Accepted Q5 per-item recommendation (`fix code`: Both are quick, low-risk user-facing polish fixes that
  remove obvious rough edges for first-time installers and CLI users.) on the 2026-12-12 triage page (submission 1). The
  maintainer requires an actual-complexity gate. Planning priority (maintainer): queue this plan at the head of the
  queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: (1) Update scripts/install.sh:1274 (and matching assertions in scripts/test-install-sh.sh,
  leaving scripts/fixtures/install-v0.27.0.sh untouched) and docs/install_uninstall.md:59 so they place `?` and the
  settings gear at the foot of the navigation rail (matching R-QDVED). (2) Clean the user-facing clap doc comments on
  `SupervisorCmd::Run` and `AgentCmd::Rename::title` in crates/farhelm/src/main.rs, moving spec rule IDs and internal
  symbol commentary into `//` comments so `--help` stays clean. If execution reveals significant complexity the plan
  didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate.
  Remove the feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-stale-open-question-comments.md`

- Outcome: `fix code`.
- Assessment: Confirmed on 04a8d5a6: 6 of 6 locations (5 of 5 reviewer records) still hold; 0 fixed, 0 covered. (1)
  crates/farhelm-supervisor/src/agent_kind/goose.rs:95-96 still says `(an open question, R-Y307A)`; R-Y307A
  (`crates/farhelm-supervisor/src/agent_kind/CONTRACT.md:94-95, 183-194`) and R-SRHNS
  (`CONTRACT/session-creation.md:458-472`) were settled in 542278a54 (#5199) as R-SRHNS's one named exception. (2)
  crates/gui/farhelm-gui/src/session_list.rs:149-150 still says
  `The session pane makes New the focus target when the helm confirms the fleet is empty (R-R9CNH leaves which control is home there open)`;
  R-R9CNH (`CONTRACT/keyboard-focus.md:56-57, 330-340`) settles on Welcome's Start a session (no home while disabled),
  matching `session_pane.rs:284, 588` and `session_pane/tests.rs:698-808`. (3)
  crates/gui/farhelm-gui/src/session_pane.rs:74-75 still says
  `(R-R9CNH, which leaves the empty fleet's home an open question)`. (4)
  crates/gui/farhelm-gui/src/templates/armed_tests.rs:453-454 still says
  `(whether it fades is that rule's open question)` for R-CST41, which
  `CONTRACT/templates-quick-launch.md:116-117, 509-523` settled as a 200 ms fade at full size with no entrance motion
  under reduced motion. (5) crates/gui/farhelm-gui/src/trash/cue.rs:3-5 still says
  `(whether the row's dashed outline first flies into the trash is that rule's open question)` for R-Z7E2H, which
  `CONTRACT/checkouts-trash.md:93-95, 372-382` now requires with the wiggle-only implementation recorded as a known gap
  waiting on R-MM3BQ. (6) crates/gui/farhelm-gui/src/trash/tests.rs:284-285 still quotes pre-542278a54 R-HHXP7 wording
  omitting continued rechecks after a failed read (`CONTRACT/checkouts-trash.md:87-88, 354-365`; settled in #5199 and
  implemented in 0d9f33249 / #5200, while the adjacent test at `:344-349` already cites the updated wording).
- Decision: Accepted Q5 per-item recommendation (`fix code`: All six locations are quick, mechanical comment-only edits
  that fit in one tiny PR with zero runtime risk. Updating them prevents future contributors and agents from treating
  settled decisions as provisional or mistaking the empty-fleet focus target for the sidebar's New button.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate. Planning priority
  (maintainer): queue this plan at the head of the queue as much as possible so spec reviewers for remaining work see
  these fixes first.
- Completion criteria: Update all 6 stale comment/docstring locations to match the settled spec rules: (1)
  crates/farhelm-supervisor/src/agent_kind/goose.rs:95-96 (R-Y307A as named exception to R-SRHNS); (2)
  crates/gui/farhelm-gui/src/session_list.rs:149-150 (Welcome's Start a session home per R-R9CNH); (3)
  crates/gui/farhelm-gui/src/session_pane.rs:74-75 (drop open-question clause on R-R9CNH); (4)
  crates/gui/farhelm-gui/src/templates/armed_tests.rs:453-454 (drop open-question clause on R-CST41's 200 ms fade); (5)
  crates/gui/farhelm-gui/src/trash/cue.rs:3-5 (state R-Z7E2H requires the outline flight and wiggle-only is its known
  gap waiting on R-MM3BQ); (6) crates/gui/farhelm-gui/src/trash/tests.rs:284-285 (align quoted R-HHXP7 text with current
  wording including failed reads). Comment-only change; run python3 -B scripts/spec-for check and formatting checks;
  remove review_feedback_queue/trailing-stale-open-question-comments.md and its INDEX.md entry. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 06: `trailing-citation-rewrite-misattributions.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed on current main (04a8d5a6): all 27 reviewer records (r01/f1 through r10/f1 plus c12/f1, spanning
  ~70 locations) still hold, with zero records fixed since reviewed commit 0707b891. Minor drift noted on main: line
  numbers shifted in several edited files; r10/f1 items (6)-(7) (R-QT6HH / R-X6VMT quotes) moved verbatim from
  crates/gui/farhelm-gui/src/terminal/attached.rs to crates/gui/farhelm-gui/src/terminal/chrome.rs:163-167; in r07/f4,
  crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs:1574 collapsed `nightly` to `nightly` (one space per
  side, which still renders as `nightly` in CommonMark and disagrees with `set_query(main.cx, " nightly ")` on line
  1583) rather than zero spaces in source; in r02/f2, R-4JAN2 now includes Antigravity (ACP), but AgentKind in
  crates/farhelm-proto/src/lib.rs:1855-1906 still contains Omp and Custom outside R-4JAN2. Breakdown of the 27 records:
  (a) Substantive wrong/neighboring rule IDs or misleading claims: r01/f1 (agent_requests.rs:7834 cites R-HFCDH instead
  of R-QK3AE), r01/f3 (terminal.rs:471,501 cites R-D7EJM instead of R-PSX9S; proto/src/io.rs:27 says R-FA3JX/R-7VNHE cut
  only viewers that stop consuming entirely), r02/f1 (proto/src/lib.rs:979,8108 cites R-RSKP3 exit-code rule for Unknown
  liveness), r02/f2 (proto/src/lib.rs:1855 AgentKind doc omits Omp/Custom from R-4JAN2), r02/f6
  (proto/src/lib.rs:396-398 claims R-H5R6G asks list be "rendered WHOLE" while R-H5R6G says holding does not mean
  drawing), r02/f7 (hook_identity.rs:2998-3002 quotes R-3XDE5 under R-H4XZZ), r03/f2 (text_input.rs:95 quotes R-T7BJX
  without citing it), r04/f1 (hosts/remove.rs:61,283, hosts/environment_tests.rs:365,
  docs/gpui/parity/settings-and-hosts.md:1799,2086 attribute Delete sandbox/container start-on-Cancel to R-4PAGG, while
  R-4PAGG is unexpected risk and R-YNKQ8 says host removal starts on confirming button), r04/f2 (hosts/settings.rs:45,
  settings/tests.rs:441 cite auto-update switch R-CST9V instead of R-ZAXXN/R-68T9A), r05/f1
  (launcher/environment_tests.rs:215 R-W2PMD; recents_view_tests.rs:385,428 R-CHJ9S), r06/f2 (filters/tests.rs:146
  R-EJKGK; operations.rs:141-143 CONTRACT/agent-cli-approvals.md vs R-3YG60; rail_notices/tests.rs:760 R-Q48J6 missing
  R-0GZCQ), r06/f3 (list_tests.rs:133 points to gui/INTERNALS.md instead of R-DQE7Y in focus/INTERNALS.md), r07/f1
  (stop.rs:15 credits R-9BG71 with R-7KJS4's acceptance), r07/f2 (selection.rs:36 cites R-JGNN8 instead of R-Q43TG),
  r08/f1 (session_list/tests.rs:959 quotes R-KD04V under R-J5DDH/R-SWM7Z), r08/f3 (card_tests.rs:1593 cites
  CONTRACT/keyboard-focus.md instead of R-KB8RG), r08/f5 (header_tests.rs:4076 cites R-KG94Z/R-51HMW for reset
  forgetting text-size hold; R-TH7YZ states it for sidebar only, R-PFA82 covers UI-session teardown), r08/f6
  (session.rs:296 R-CTQCG vs R-269TH; settings.rs:32 R-GP73S vs R-ZAXXN; recipe_tests.rs:901 R-JXQ38 vs R-327ED), r09/f1
  (sounds.rs:10 R-48FS7 vs R-85PA5; templates/armed.rs:234 R-Y78T9 vs R-B589R; sidebar.rs:3 R-HMEQP/R-SJJ3S;
  dispatch_tests.rs:1167 R-Y78T9 vs R-RTA1T), r09/f3 (templates/editor.rs:24, editor_tests.rs:880,1490 cite
  initial-prompt rule R-FFS9P for all template text fields, matching R-FFS9P's own enforced_by but wider than its text),
  r10/f1 item 16 (docs/gpui/screenshot-scenes.json:2378 calls R-8JZA6 an "accepted gap" when layers/CONTRACT.md marks it
  a "Known gap"), and c12/f1 (crates/farhelm-common/src/supervisor_socket.rs:134 falsely states the crate's tests spawn
  no processes, while crates/farhelm-common/src/files.rs:1245,1607 both call Command::new). (b) Stale verbatim quotes
  from retired root spec or PLAN_M6 under rule IDs whose substance mostly matches: r01/f2 (6 locations, including
  R-MYHGM "marked stale", R-08DR0 "host-unreachable notice", R-9A5T9 "names are never a refusal", R-93YW1
  "ask-don't-guess"), r03/f1 (~20 locations, also including wrong-rule quotes at desktop/updates.rs:9 R-WJQWR vs
  R-AP3N5, feedback/tests.rs:257,280,406, focus_tests.rs:1981 R-YNKQ8 vs R-9K1CK), r07/f3 (8 locations, also missing
  R-P951M and R-AVK7G), and r10/f1 items 1-15,17 (including files/tests.rs:1247 R-VSRPH vs R-MMYJW,
  trash/listing/tests.rs:475-476 missing R-WC0GZ, gui-e2e-smoke.py:1174-1176 R-0JGEP vs R-7RRYK). (c) Prose/docstring
  breaks: r01/l3 (manager.rs:2994-2995 dropped verb "and R-1QVQG never the session list") and r07/f4
  (quick_switcher/tests.rs:1574 collapsed spaces in `nightly`). (d) Four small spec gaps surfaced: r04/f1 (Delete
  sandbox/container focus on Cancel vs R-YNKQ8/R-4PAGG), r08/f5 (reset forgets text-size hold missing from
  R-KG94Z/R-51HMW), r09/f3 (R-FFS9P text scoped to prompt despite every-field enforced_by test), and r06/f2 item 1
  (whole-query replacement on PUT /ui/session-query missing from ui_channel/CONTRACT.md).
- Decision: Accepted Q5 per-item recommendation (`fix spec+code`: Misleading rule links, false concurrency comments, and
  calling an open gap accepted can cause future contributors or automated compliance checks to undo intentional
  safeguards (such as starting sandbox deletion on Cancel or retrying a socket test across process forks). Fixing both
  the comments and the four small specification wording gaps keeps the codebase and specification aligned in one pass;
  alternatively, you can scope the fix to only the substantive misattributions and spec gaps to avoid low-value
  quote-rewording churn, or discard the whole bundle if comment cleanup is not worth the effort right now.) on the
  2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate. Planning priority
  (maintainer): queue this plan at the head of the queue as much as possible so spec reviewers for remaining work see
  these fixes first.
- Completion criteria: Fix the confirmed comment, citation, and prose defects across all 27 records in
  trailing-citation-rewrite-misattributions.md (including the two moved comments in
  crates/gui/farhelm-gui/src/terminal/chrome.rs:163-167, the false process-spawning comment in
  crates/farhelm-common/src/supervisor_socket.rs:134, the "accepted gap" vs "Known gap" wording for R-8JZA6 in
  docs/gpui/screenshot-scenes.json:2378, the dropped verb in crates/farhelm-helm/src/manager.rs:2994-2995, and the
  `nightly` code span in crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs:1574). Replace stale verbatim
  quotes with either the cited rule's current text or unquoted paraphrases. Reconcile the four surfaced spec gaps: (1)
  clarify in CONTRACT/keyboard-focus.md (R-YNKQ8 / R-4PAGG) whether deleting a disposable sandbox or container starts
  focus on Cancel; (2) state in R-KG94Z (or R-51HMW) that a reset forgets an unanswered terminal text-size hold,
  matching R-TH7YZ; (3) widen R-FFS9P (or add a companion rule in CONTRACT/templates.md) so the invisible-formatting
  escaping and remove-then-add reset apply to every template editor text field, matching its enforced_by test; and (4)
  state whole-query replacement for PUT /ui/session-query beside R-EJKGK in
  crates/farhelm-helm/src/ui_channel/CONTRACT.md (or stop citing R-EJKGK for it). Run
  `python3 -B scripts/spec-for check` and remove the feedback item and its INDEX.md entry in the same change. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 07: `trailing-subscription-removal-docs-stale.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). docs/gpui/parity/settings-and-hosts.md:414-433 still describes "the
  agent-login kinds with Codex's `auth.json` pasted or chosen through the platform's file dialog" and cites deleted
  tests (`a_chosen_codex_login_is_hidden_and_saved_only_on_submit`, `switching_agents_empties_the_secret`,
  `a_cancelled_file_dialog_frees_choose_file`), and lines 1287-1292 cite deleted/renamed tests
  (`claude_modes_keep_drafts_and_submit_only_the_selected_credentials`,
  `codex_modes_keep_drafts_and_submit_exclusive_selections`, `switching_an_agents_mode_keeps_each_modes_draft`) and "a
  local refusal for Subscription without a login". Also crates/gui/farhelm-gui/src/components/text_input.rs:39-40 still
  lists "or a credential" among `TextInputState::new_growing` callers, while `git grep new_growing` confirms no
  credential editor uses it.
- Decision: Accepted Q5 per-item recommendation (`fix code`: Quick cleanup if the parity checklist is still kept
  current; also completely safe to discard if the checklist is no longer actively relied on.) on the 2026-12-12 triage
  page (submission 1). The maintainer requires an actual-complexity gate. Planning priority (maintainer): queue this
  plan at the head of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Update the Credentials and recipe-credential sections of docs/gpui/parity/settings-and-hosts.md
  to note that agent-login cases were retired under R-RCF9H and point to the surviving/renamed tests, and remove "or a
  credential" from the module doc comment in crates/gui/farhelm-gui/src/components/text_input.rs. If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 08: `trailing-clear-choice-comment.md`

- Outcome: `fix code`.
- Assessment: Confirmed in crates/farhelm-supervisor/src/direct_agent/acp.rs:2835-2902 on main (04a8d5a6). Lines
  2835-2837 ('The option and value that set `category` to `wanted`, and whether it is already the current value. A value
  matches by ID, or by name ignoring case.') sit directly above enum CarriedChoice (2838-2847), contradicting
  carried_choice's docstring at 2849-2856 ('Matched by exact choice ID only') and R-A6JEC, while find_choice (2877-2902)
  lacks its docstring. Zero runtime effect.
- Decision: Accepted Q5 per-item recommendation (`fix code`: A wrong doc comment right above a type can mislead future
  readers about an exact-ID matching rule, and moving three lines is trivial.) on the 2026-12-12 triage page (submission
  1). The maintainer requires an actual-complexity gate. Planning priority (maintainer): queue this plan at the head of
  the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Move the misplaced three-line doc comment from CarriedChoice
  (crates/farhelm-supervisor/src/direct_agent/acp.rs:2835-2837) onto find_choice (lines 2877-2902) so CarriedChoice
  documents exact-ID carried choices only and find_choice carries its matching-by-ID-or-label documentation per R-A6JEC.
  If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the
  cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 09: `trailing-ready-order-comment.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (`04a8d5a68`). The inline comment in
  `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1067-1069` (`Core::emit`) states: "the desktop app sends its
  own waiting prompts on `Ready` unless it knows of a running turn, and one sent then would only wait behind that turn
  here, out of the user's reach." That is accurate only for between-turn agents (`meta.mid_turn_prompts == false`). For
  mid-turn agents such as Antigravity (ACP), `crates/gui/farhelm-gui/src/direct_agent/view.rs:1450-1456`
  (`agent_takes_prompt`) admits queued prompts even while a turn is running (unless a permission request waits), and
  `crates/farhelm-supervisor/src/direct_agent/acp.rs:1620-1646` delivers them immediately mid-turn (ending the open
  turn) rather than holding them behind that turn. Updating the comment to describe the supervisor's own sequencing
  obligation (`R-ZE9PQ`, `R-6A50T`) and cite `R-89Q4W` / `R-S4ME6` without overstating the GUI's gate aligns with
  `.agents/spec-compliance-review.md` ("Comment scope"). Pure comment inaccuracy; no runtime defect. Not covered by
  plans, `BUGS.md`, or `review_feedback_queue/FILTER.md`.
- Decision: Accepted Q5 per-item recommendation (`fix code`: It is a three-line comment fix in a subtle startup-ordering
  path where a misleading explanation could easily cause a future bug.) on the 2026-12-12 triage page (submission 1).
  The maintainer requires an actual-complexity gate. Planning priority (maintainer): queue this plan at the head of the
  queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Revise the comment in `crates/farhelm-supervisor/src/direct_agent/runtime.rs:1062-1072` so it
  explains the supervisor's sequencing contract (`R-ZE9PQ`, `R-6A50T`) accurately for both between-turn and mid-turn
  agents (citing `R-89Q4W` and `R-S4ME6`) rather than stating the between-turn desktop gate unconditionally. No behavior
  change. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan,
  explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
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

No unnecessary new mechanisms or runtime duplication were found; the 9-PR stack (required one-PR-per-outcome by
execute-outcomes.md) and the spec-text-accuracy.md dependency are justified. Two product-contract wording choices in PR
06 (CONTRACT/keyboard-focus.md R-YNKQ8/R-4PAGG for sandbox/container delete focus, and CONTRACT/templates.md R-FFS9P
widen-in-place vs. companion rule) were left open by outcomes.md and need maintainer approval before unattended
execution. Four narrow cleanups should also be folded into the goal file: prefer unquoted paraphrases over verbatim spec
re-quoting across PR 06's ~40+ stale quotes, keep PR 01's five per-agent edits brief by relying on the linked
start-a-session.mdx#workspace-trust section, amend releasing/changelog.d/terminal-tab-shortcuts.md in PR 02 rather than
adding a new fragment, and correct draft.md's scripts/spec-for path list (which currently includes untouched evidence
files and omits PR 01's other four agent docs and most of PR 06's edited files and module specs).

PR 01: Update website/src/content/docs/docs/agents/{codex,muse,pi,antigravity,claude}.md to align host-scope wording
with website/src/content/docs/docs/using/start-a-session.mdx#workspace-trust,
crates/gui/farhelm-gui/src/settings/agent_trust.rs (TRUST_LAUNCHES), and CONTRACT/launch-agent-options.md (R-DAWVX),
keeping detailed rules in the linked start-a-session section. PR 02: Update Choice::SkipSessionConfirmations::help (and
tooltip if needed) in crates/gui/farhelm-gui/src/settings/choices.rs:305-307,357-360 (reused automatically by
settings/search.rs Entry::choice) and remove the stale curation caveat in
releasing/changelog.d/terminal-tab-shortcuts.md:15-16 instead of adding a second fragment. PR 03: Clean up the dangling
Linux file-path clause in website/src/content/docs/docs/using/work-in-a-session.mdx:87-88 (after spec-text-accuracy PR
12 edits later in the file). PR 04: Update scripts/install.sh:1274, matching assertions in
scripts/test-install-sh.sh:1524,1923,2049 (leaving scripts/fixtures/install-v0.27.0.sh untouched), and
docs/install_uninstall.md:59 per R-QDVED; clean clap /// doc comments on SupervisorCmd::Run (:1403-1404) and
AgentCmd::Rename::title (:285-295) in crates/farhelm/src/main.rs, moving internal tokens into // comments (all other
R-XXXXX doc comments in main.rs are hidden, overridden, or non-clap). PR 05: Update the 6 stale open-question/rule-quote
comments in goose.rs:95-96, session_list.rs:149-150, session_pane.rs:74-75, templates/armed_tests.rs:453-454,
trash/cue.rs:3-5, and trash/tests.rs:284-285. PR 06: Apply the 4 spec edits in place without minting unnecessary IDs
(CONTRACT/keyboard-focus.md R-YNKQ8/R-4PAGG and CONTRACT/templates.md R-FFS9P per maintainer approval;
terminal/CONTRACT.md R-KG94Z adding the reset clause and header_tests.rs enforced_by; ui_channel/CONTRACT.md R-EJKGK
adding whole-query replacement), fix all 27 citation/comment records (including chrome.rs:163-167,
supervisor_socket.rs:134, screenshot-scenes.json:2378, manager.rs:2994-2995, quick_switcher/tests.rs:1574) preferring
unquoted paraphrases over verbatim spec copies, and replace draft.md's mis-scoped scripts/spec-for path list with the
actually edited paths. PR 07: Update docs/gpui/parity/settings-and-hosts.md:414-433,1287-1292 (non-overlapping with
PR 06) and remove "or a credential" in crates/gui/farhelm-gui/src/components/text_input.rs:39-40 (non-overlapping with
PR 06). PR 08: Move the 3-line doc comment from CarriedChoice to find_choice in
crates/farhelm-supervisor/src/direct_agent/acp.rs:2835-2877. PR 09: Revise the Core::emit sequencing comment in
crates/farhelm-supervisor/src/direct_agent/runtime.rs:1062-1072 to cover both between-turn and mid-turn agents (R-ZE9PQ,
R-6A50T, R-89Q4W, R-S4ME6). Every PR also removes its queue file/INDEX.md entry and archives its TRIAGE_OUTCOMES.md
record per execute-outcomes.md.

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
with any `## Decisions`), obtain this plan's record directory with
`cargo xtask records path plan/docs-and-comment-cleanup` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open `plan/docs-and-comment-cleanup/*` PRs
exist on GitHub, read the entire log, all open `plan/docs-and-comment-cleanup/*` PRs, and any `## Decisions` section on
`main@origin`, cross-check against GitHub (GitHub is authoritative for what was pushed), and complete the resume check
per `plans/.agents/executing.md`, "Executing one plan", step 7 before doing new work. If neither exists, this is a fresh
start.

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
  on `main@origin` (or on this plan's own open `plan/docs-and-comment-cleanup/*` PRs when resuming, after a careful
  rebase onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/docs-and-comment-cleanup/<nn>-<short-name>` (for example `plan/docs-and-comment-cleanup/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/docs-and-comment-cleanup/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/docs-and-comment-cleanup executor -m 'push <bookmark>'`), then push the
  bookmark, and log the pushed commit ID in `plan/docs-and-comment-cleanup`'s `log.md` (`plans/.agents/executing.md`,
  step 9).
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

- **Status file:** `farhelm-plan-docs-and-comment-cleanup-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/docs-and-comment-cleanup`
  record directory.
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

Log major design and implementation decisions in `plan/docs-and-comment-cleanup`'s `log.md` as they happen with a
scannable `DECISION` label and the alternatives considered, especially choices that could reasonably have gone another
way.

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

This goal is done when the linear stack of open draft `plan/docs-and-comment-cleanup/*` PRs (open, not ready, not
merged) covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/agent-cli-approvals.md CONTRACT/checkouts-trash.md CONTRACT/destructive-consent.md CONTRACT/feedback-announcements-help.md CONTRACT/keyboard-focus.md CONTRACT/launch-agent-options.md CONTRACT/session-creation.md CONTRACT/sessions-delete.md CONTRACT/templates-quick-launch.md CONTRACT/templates.md crates/farhelm-common/src/files.rs crates/farhelm-common/src/supervisor_socket.rs crates/farhelm-helm/src/manager.rs crates/farhelm-helm/src/ui_channel/CONTRACT.md crates/farhelm-helm/src/workspace_trust.rs crates/farhelm-proto/src/lib.rs crates/farhelm-supervisor/src/agent_kind/CONTRACT.md crates/farhelm-supervisor/src/agent_kind/goose.rs crates/farhelm-supervisor/src/direct_agent/acp.rs crates/farhelm-supervisor/src/direct_agent/runtime.rs crates/farhelm/src/main.rs crates/gui/farhelm-gui/src/components/text_input.rs crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/session_list.rs crates/gui/farhelm-gui/src/session_list/quick_switcher/tests.rs crates/gui/farhelm-gui/src/session_pane.rs crates/gui/farhelm-gui/src/settings/agent_trust.rs crates/gui/farhelm-gui/src/settings/choices.rs crates/gui/farhelm-gui/src/templates/armed_tests.rs crates/gui/farhelm-gui/src/terminal/attached.rs crates/gui/farhelm-gui/src/terminal/chrome.rs crates/gui/farhelm-gui/src/trash/cue.rs crates/gui/farhelm-gui/src/trash/tests.rs docs/gpui/parity/settings-and-hosts.md docs/gpui/screenshot-scenes.json docs/install_uninstall.md releasing/changelog.d/terminal-tab-shortcuts.md scripts/fixtures/install-v0.27.0.sh scripts/install.sh scripts/spec-for scripts/test-install-sh.sh website/src/content/docs/docs/agents/codex.md website/src/content/docs/docs/using/start-a-session.mdx website/src/content/docs/docs/using/work-in-a-session.mdx
```

### Must honor

- R-765KA: Keep user documentation statements in the five agent guides and Work in a session accurate to ordinary
  product operation.
- R-VY0JW: Keep host-scope qualifications for workspace trust in the per-agent guides rather than dropping them.
- R-RCF9H: Keep the parity checklist aligned with the removal of agent vendor OAuth and subscription login credentials.
- R-0GZCQ: Preserve the failed-clear error-surfacing requirement when fixing the citation in rail_notices/tests.rs.
- R-JF35D: Keep all CLI command, subcommand, and flag names unchanged when cleaning clap help comments in
  crates/farhelm/src/main.rs.
- R-CR7XB: Keep the Skip session confirmations help text aligned with the listed skipped actions and exceptions.
- R-KZ5JW: Keep environment session Delete listed as never skipped by Skip session confirmations.
- R-HXPNJ: Keep YOLO, host, and trash confirmations listed as excluded in the Skip session confirmations help text.
- R-0CP42: Keep the Skip session confirmations switch in Settings -> Sessions naming Stop, Delete, Replace, Restart, tab
  Close and excluding YOLO, host, and trash questions.
- R-QDVED: Place the ? button and settings gear at the foot of the host/navigation rail in scripts/install.sh,
  scripts/test-install-sh.sh, and docs/install_uninstall.md.
- R-TJG0J: Keep the installer's side-by-side release marker text intact in scripts/install.sh when updating the
  post-install feedback message.
- R-SY01J: Keep scripts/install.sh compatible with scripts/build-desktop-binary.sh's marker lookup.
- R-AZEA4: Leave the verbatim historical scripts/fixtures/install-v0.27.0.sh handoff fixture untouched.
- R-K76M5: Keep ordinary shell --help working and user-readable without internal spec IDs or code identifiers.
- R-B77ZX: Keep CLI subcommand derivation for farhelm agent instructions unchanged when cleaning clap help comments.
- R-MHSFN: Keep R-FFS9P's widened wording consistent with the save refusal for commands and session names containing
  control or invisible formatting characters.
- R-8C32M: Keep the parity checklist accurate to the current two-list Credentials catalog (GitHub tokens and API
  endpoint tokens).
- R-4GJDX: Keep the parity checklist accurate to the None | API endpoint recipe credential choices.
- R-R7KJH: Keep the parity checklist accurate to switching modes keeping the endpoint draft.
- R-VRQS8: Keep the parity checklist aligned with removed Claude and Codex login credentials.
- R-H5R6G: Ensure the farhelm-proto listing-cap comment reflects that the list is served and held whole without
  requiring every row to be drawn.
- R-QK3AE: Cite R-QK3AE (not R-HFCDH) for holding plain restart to the cached launch shown on its card.
- R-7KJS4: Cite R-7KJS4 (not R-9BG71) for the accepted gap that tabs opened after a tab-naming Stop prompt are closed.
- R-Q43TG: Cite R-Q43TG (not R-JGNN8) for attention before an alert began not withdrawing a later alert.
- R-P8B0C: Keep the per-agent docs aligned with the independent workspace-trust switches for Codex, Muse, Pi, and
  Antigravity (TUI) on non-disposable hosts.
- R-X4VC4: Keep the per-agent docs aligned with disposable destinations enabling trust automatically and all other
  destinations (local, SSH, persistent Add host) following Settings.
- R-765KA (CONTRACT/global.md): keep updated agent and paste-upload docs accurate for ordinary operation without
  introducing contradictory caveats.
- R-RCF9H (CONTRACT/global.md): keep removed vendor OAuth/subscription login flows retired when cleaning parity and
  text-input docs.
- R-0GZCQ (CONTRACT/global.md): cite R-0GZCQ for failed Clear resolved surfacing in rail_notices/tests.rs.
- R-JF35D (INTERNALS.md): keep CLI commands, subcommands, and flags unchanged when cleaning --help prose in
  crates/farhelm/src/main.rs.
- R-6A0P2 (CONTRACT/durability-and-upgrades.md): keep scripts/install.sh's update closing line unchanged when updating
  the fresh-install feedback prompt.
- R-83Q6H (CONTRACT/harness-claude.md): keep claude.md workspace-trust wording accurate for structured launches outside
  home checks.
- R-H5FQP (CONTRACT/harness-claude.md): state in claude.md that the Claude trust switch applies on hosts that follow
  Settings.
- R-83YSA (CONTRACT/harness-codex.md): state in codex.md, muse.md, and pi.md that their trust switches apply on hosts
  that follow Settings.
- R-ZED3J (CONTRACT/harness-codex.md): preserve the statement that Codex, Muse, and Pi trust switches leave saved agent
  configuration unchanged.
- R-SHZAK (CONTRACT/harness-muse.md): preserve muse.md's --trust-workspace and Muse config/YOLO precedence details.
- R-0KRD4 (CONTRACT/harness-pi.md): preserve pi.md's --approve description without claiming a trust hint band.
- R-PAD9D (CONTRACT/sessions-delete.md): state in Settings help that deleting a single session with open terminal tabs
  still asks (while bulk Delete follows the switch).
- R-ZHVGQ (CONTRACT/sessions-restart.md): keep Settings help consistent with Restart skipping its working-agent
  confirmation when session confirmations are skipped.
- R-9H18Q (CONTRACT/sessions-restart.md): keep Settings help consistent with Replace skipping confirmation when session
  confirmations are skipped.
- R-4JAN2 (CONTRACT/sessions-restart.md): do not claim in AgentKind docs that R-4JAN2 lists OMP or Custom.
- R-H4XZZ (CONTRACT/sessions-restart.md): keep R-H4XZZ cited for report-only conversation identity in hook_identity.rs.
- R-3XDE5 (CONTRACT/sessions-restart.md): cite R-3XDE5 for Restart staying unavailable rather than starting fresh in
  hook_identity.rs.
- R-EGXWB (CONTRACT/session-creation.md): preserve farhelm agent rename control-character refusal when moving rule-ID
  notes out of --help.
- R-34SJ0 (CONTRACT/session-creation.md): preserve farhelm agent rename 64 KiB title bound when moving internal names
  out of --help.
- R-SRHNS (CONTRACT/session-creation.md): describe Goose's resume env switch in goose.rs as R-SRHNS's one named
  exception.
- R-Y307A (crates/farhelm-supervisor/src/agent_kind/CONTRACT.md): drop the stale open-question wording on R-Y307A in
  goose.rs.
- R-Z7E2H (CONTRACT/checkouts-trash.md): state in trash/cue.rs that R-Z7E2H requires the outline flight and wiggle-only
  is its known gap waiting on R-MM3BQ.
- R-HHXP7 (CONTRACT/checkouts-trash.md): align the R-HHXP7 quote in trash/tests.rs to include continued rechecks after a
  failed read.
- R-G5X23 (CONTRACT/checkouts-trash.md): keep R-G5X23 cited only for the bobbing trash can in trash/listing/tests.rs.
- R-WC0GZ (CONTRACT/checkouts-trash.md): cite R-WC0GZ for the trash button's refusal tooltip in trash/listing/tests.rs.
- R-453WA (CONTRACT/terminal-tabs.md): keep Settings help consistent with terminal tab closes skipping confirmation
  under the switch.
- R-W8CDF (CONTRACT/terminal-tabs.md): align R-W8CDF quotes in terminal/set.rs and set/tests.rs with current wording.
- R-X6VMT (CONTRACT/terminal-tabs.md): align R-X6VMT quotes in terminal/chrome.rs and terminal/set.rs with current
  wording.
- R-1TMAS (CONTRACT/terminal-tabs.md): align R-1TMAS quote in terminal/set/tests.rs with current wording.
- R-FA3JX (CONTRACT/terminal-core.md): state accurately in farhelm-proto/src/io.rs that slow viewers are served down to
  a stall floor.
- R-X59H1 (CONTRACT/terminal-core.md): reflect the stall timeout floor accurately in farhelm-proto/src/io.rs.
- R-7VNHE (CONTRACT/terminal-core.md): do not claim in farhelm-proto/src/io.rs that only completely stopped viewers are
  detached.
- R-X2Z4P (CONTRACT/terminal-core.md): align R-X2Z4P quotes in terminal/attached.rs and attached/tests.rs.
- R-QT6HH (CONTRACT/terminal-core.md): align R-QT6HH quote in terminal/chrome.rs.
- R-F39XV (CONTRACT/host-operation-waits.md): keep manager.rs provisioning-lock docstring accurate for registry edits
  waiting on installs.
- R-1QVQG (CONTRACT/host-operation-waits.md): restore the verb in manager.rs so it states R-1QVQG never lets the session
  list wait.
- R-RSKP3 (CONTRACT/session-status-row.md): stop citing R-RSKP3 (exit codes) for SessionStatus::Unknown liveness in
  farhelm-proto/src/lib.rs.
- R-NDD3T (CONTRACT/session-status-row.md): align SessionStatus::Unknown comments in farhelm-proto/src/lib.rs with
  unclassified-status rules.
- R-A2A3P (CONTRACT/session-status-row.md): align SessionStatus::Unknown comments in farhelm-proto/src/lib.rs with
  R-A2A3P.
- R-G2PSX (CONTRACT/session-status-row.md): align R-G2PSX quote in components/tests/hover_help.rs.
- R-X3YRS (CONTRACT/session-status-row.md): align R-X3YRS quote in session_list/row_marks_tests.rs.
- R-XJB4D (CONTRACT/session-status-row.md): keep R-XJB4D cited accurately in session_list/row_marks_tests.rs.
- R-P951M (CONTRACT/session-status-row.md): cite R-P951M for observed YOLO never making a shield safer in
  row_marks_tests.rs.
- R-C659A (CONTRACT/session-status-row.md): stop attributing selected-row mark inversion (R-AVK7G) to R-C659A in
  row_marks_tests.rs.
- R-AVK7G (CONTRACT/session-status-row.md): cite R-AVK7G for selected-row mark inversion in row_marks_tests.rs.
- R-Y12FT (CONTRACT/session-status-row.md): align R-Y12FT quote in session_list/row_tests.rs.
- R-X848T (CONTRACT/session-status-row.md): align R-X848T quote in session_list/seen_tests.rs.
- R-SEM24 (CONTRACT/session-status-row.md): align R-SEM24 quote in session_list/summary_tests.rs.
- R-Q48J6 (CONTRACT/notifications-notices.md): align R-Q48J6 quote in rail_notices/tests.rs.
- R-PSX9S (crates/farhelm-proto/CONTRACT.md): cite R-PSX9S (not R-D7EJM) for forwarding terminal detach codes in
  farhelm-helm/src/terminal.rs.
- R-A265B (crates/farhelm-proto/CONTRACT.md): keep farhelm-proto/src/io.rs aligned with the 60 s no-byte-progress writer
  bound.
- R-T1DS6 (crates/farhelm-proto/CONTRACT.md): keep parity docs aligned with retired claude_login/codex_login kinds.
- R-RQCY2 (crates/farhelm-proto/src/gui_api/CONTRACT.md): keep PUT /ui/session-query ordered-lane behavior unchanged.
- R-NVPBC (crates/farhelm-helm-client/CONTRACT.md): keep terminal.rs detach comments consistent with reattaching on
  taken_over.
- R-A6JEC (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): move the ID-or-label doc comment onto find_choice in
  acp.rs so CarriedChoice reflects exact-ID matching only.
- R-ZE9PQ (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): keep runtime.rs Core::emit comment accurate that
  Ready comes after its step's events.
- R-S4ME6 (crates/farhelm-supervisor/src/direct_agent/CONTRACT.md): state in runtime.rs that mid-turn agents accept
  prompts immediately during an open turn.
- R-6A50T (crates/farhelm-proto/src/direct_agent/CONTRACT.md): keep runtime.rs comment aligned with
  UserPrompt/TurnStarted arriving before Ready.
- R-A2BX8 (SHARED/running-sessions.md): keep taught CLI commands, flags, and output formats unchanged when editing
  main.rs --help comments.
- R-NR3X6 (SHARED/mac-bundle-layout.md): leave scripts/fixtures/install-v0.27.0.sh and bundle/ownership-record mechanics
  untouched when editing scripts/install.sh.
- R-DAWVX (CONTRACT/launch-agent-options.md): Per-agent docs must reflect that local hosts, SSH hosts, and persistent
  hosts created with Add host follow Settings for workspace trust.
- R-WCNA4 (CONTRACT/launch-agent-options.md): Keep disposable session-owned sandboxes and containers distinct as
  automatic workspace trust in per-agent docs.
- R-3VXG8 (CONTRACT/session-view.md): Keep Settings help for Skip session confirmations accurate to R-CR7XB's open-tabs
  and environment-session Delete limits.
- R-R6TZG (CONTRACT/keyboard-focus.md): Keep updated Settings help and tooltip text exposed to assistive technology.
- R-ZT4FW (CONTRACT/attachments.md): Keep work-in-a-session.mdx true to flavor-based paste/upload classification (files,
  images, then text).
- R-PGWZB (CONTRACT/attachments.md): Keep work-in-a-session.mdx true to file and image upload on both macOS and Linux.
- R-E2PP7 (CONTRACT/attachments.md): Keep Paste via file upload docs accurate for plain-text file upload.
- R-5VAXZ (CONTRACT/attachments.md): Keep Paste via file upload docs accurate that files and images upload as for
  ordinary paste.
- R-GD5AH (CONTRACT/install-local.md): Keep docs/install_uninstall.md accurate in user-facing terms (gear at the foot of
  the navigation rail).
- R-1JJ7G (CONTRACT/install-local.md): Keep scripts/install.sh printing the uninstall command and
  docs/install_uninstall.md documenting it.
- R-KDMAC (CONTRACT/install-local.md): Leave frozen pre-handoff fixture scripts/fixtures/install-v0.27.0.sh untouched.
- R-92E25 (SHARED/updater-installer.md): Preserve the installer's permanent FARHELM_VERSION / FARHELM_INSTALL_SUMS_FILE
  interface when editing scripts/install.sh.
- R-AP3N5 (CONTRACT/settings-and-preferences.md): Keep docs/install_uninstall.md placing the Settings gear at the foot
  of the host rail.
- R-RAXFJ (CONTRACT/hosts-ui.md): Keep installer and docs placing Hosts, Settings, and ? Help at the foot of the host
  rail.
- R-5D35T (crates/farhelm/src/agent/CONTRACT.md): Keep HYPHEN_VALUE_HELP and hyphen-leading positional guidance intact
  on AgentCmd::Rename when cleaning clap doc comments.
- R-0M53W (crates/farhelm/src/agent/CONTRACT.md): Keep farhelm agent instructions generated verb list intact when
  editing crates/farhelm/src/main.rs.
- R-ZZXEG (crates/farhelm/src/agent/CONTRACT.md): Preserve the cross-version CLI surface (subcommands, flags, output)
  when cleaning --help prose.
- R-FNKWQ (CONTRACT/hosts-supported-setup.md): Keep farhelm supervisor run foreground behavior unchanged while removing
  leaked R-FNKWQ from --help.
- R-R9CNH (CONTRACT/keyboard-focus.md): Align session_list.rs and session_pane.rs comments with Welcome's Start a
  session empty-fleet home.
- R-CST41 (CONTRACT/templates-quick-launch.md): Align templates/armed_tests.rs comment with the settled 200 ms sequence
  pill fade.
- R-MM3BQ (crates/gui/farhelm-gui/src/session_list/CONTRACT.md): Align trash/cue.rs comment with wiggle-only being a
  known gap waiting on outline flight.
- R-8JZA6 (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Describe R-8JZA6 as a known gap, not an accepted gap, in
  docs/gpui/screenshot-scenes.json.
- R-RCF9H (CONTRACT/global.md): Keep parity docs and text_input.rs aligned with the removal of agent vendor
  OAuth/subscription login credentials.
- R-89Q4W (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Keep runtime.rs comment accurate for both between-turn
  and mid-turn direct agents.
- R-F64VS (INTERNALS.md): Do not edit maintainer-confirmed R-YNKQ8/R-4PAGG without explicit maintainer approval.
- R-4DGJ9 (INTERNALS.md): Reconcile all R-4PAGG/R-YNKQ8 comments across hosts/, settings/, and prompt.rs once the
  maintainer decides.
- R-48XTJ (INTERNALS.md): Add no per-harness or per-provider branches outside the exhaustive maps.

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). Every product-rule (`CONTRACT/<part>.md`) and approval-gated rule (`R-7NVTN`) edit marked as
maintainer-approved below was approved verbatim by the maintainer on 2026-12-13.

#### 1. `R-FFS9P` in `CONTRACT/templates.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary:
  >
  > - R-FFS9P: The editor's initial prompt is a growing multiline box, offered when the agent supports it or none is
  >   set; it says it is sent on every launch.
  >
  > Detail:
  >
  > ### R-FFS9P: The editor's initial prompt
  >
  > The box grows with its text up to a cap and then scrolls, and is offered on the agent tab. It explains that the
  > message is sent on every launch from the template and can be edited in the launcher first; the list summary mentions
  > it. Newline and tab remain editable. Invisible formatting is shown escaped and read-only, retaining its raw value
  > through unrelated saves; removing and adding the field replaces it.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-FFS9P: The editor's initial prompt is a growing multiline box, offered when the agent supports it or none is
  >   set, saying it is sent on every launch; in any editor text field, invisible formatting is shown escaped and
  >   read-only and keeps its raw value through unrelated saves until replaced (R-MHSFN still refuses saving commands
  >   and session names with such characters).
  >
  > Detail:
  >
  > ### R-FFS9P: The editor's initial prompt and escaped text fields
  >
  > The initial prompt box grows with its text up to a cap and then scrolls, and is offered on the agent tab. It
  > explains that the message is sent on every launch from the template and can be edited in the launcher first; the
  > list summary mentions it. Newline and tab remain editable. In every template editor text field (template name,
  > session name, commands, model, folder, and initial prompt), invisible formatting is shown escaped and read-only,
  > retaining its raw value through unrelated saves (subject to R-MHSFN's save refusals for session names and commands);
  > removing and adding a field—or choosing Replace name for the template name—replaces it with a fresh value.

#### 2. `R-EJKGK` in `crates/farhelm-helm/src/ui_channel/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary:
  >
  > - R-EJKGK: The session-list query is the channel-local command PUT /ui/session-query, which the channel handles
  >   itself and never routes.
  >
  > Detail:
  >
  > ### R-EJKGK: The session-list query is channel-local
  >
  > The channel handles `PUT /ui/session-query` itself and never routes it to the HTTP router.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-EJKGK: The session-list query is the channel-local command PUT /ui/session-query, which the channel handles
  >   itself without routing; each accepted PUT replaces the whole query (omitted fields reset), while a refused one
  >   keeps the prior query.
  >
  > Detail:
  >
  > ### R-EJKGK: The session-list query is channel-local
  >
  > The channel handles `PUT /ui/session-query` itself and never routes it to the HTTP router. Each accepted PUT
  > replaces the channel's whole session query—omitted filter, sort, cap, or selected-session fields reset rather than
  > merging with the prior query (handing sort back to the stored preference when omitted)—while a refused PUT leaves
  > the prior query in force.

#### 3. `R-0CP42` in `CONTRACT/destructive-consent.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary:
  >
  > - R-0CP42: Settings' Sessions section holds the switch, off by default; its help names what it skips and what it
  >   excludes.
  >
  > Detail:
  >
  > ### R-0CP42: Where the switch lives
  >
  > Beyond R-CR7XB (what the switch skips): the switch is in Settings' Sessions section, off by default. Its help names
  > Stop, Delete, Replace, Restart and tab Close and excludes YOLO, host and trash questions.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-0CP42: Settings' Sessions section holds the switch, off by default; its help names what it skips and what it
  >   excludes.
  >
  > Detail:
  >
  > ### R-0CP42: Where the switch lives
  >
  > Beyond R-CR7XB (what the switch skips): the switch is in Settings' Sessions section, off by default. Its help names
  > Stop, Delete, Replace, Restart and tab Close and notes the exclusions: YOLO, host and trash questions, deleting a
  > single session with open terminal tabs (R-PAD9D), and deleting a sandbox or container session (R-KZ5JW).

#### 4. `R-YNKQ8` in `CONTRACT/keyboard-focus.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > - R-YNKQ8: The confirmations for session Stop, Delete, Replace and Restart, tab close, host setup, removal and
  >   uninstall, and permanent trash deletion start on the confirming button, or on Cancel when it is disabled.

- **Approved / planned new text:**

  > - R-YNKQ8: The confirmations for session Stop, Delete, Replace and Restart, tab close, host setup, ordinary host
  >   removal and uninstall, and permanent trash deletion start on the confirming button, or on Cancel when it is
  >   disabled; deleting a disposable sandbox or container host starts on Cancel (R-4PAGG).

#### 5. `R-4PAGG` in `CONTRACT/keyboard-focus.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > - R-4PAGG: Prompts that warn of an unexpected risk start on Cancel.

- **Approved / planned new text:**

  > - R-4PAGG: Prompts that warn of an unexpected risk, and confirmations that irreversibly delete a disposable sandbox
  >   or container host, start on Cancel.

#### 6. `R-KG94Z` in `crates/gui/farhelm-gui/src/terminal/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > - R-KG94Z: A terminal text size step writes `terminal_text_size` to the helm and shows at once, held ahead of the
  >   store until the helm replies to the latest write; the terminals then show the size the helm stores.

- **Approved / planned new text:**

  > - R-KG94Z: A terminal text size step writes `terminal_text_size` to the helm and shows at once, held ahead of the
  >   store until the helm replies to the latest write, and forgotten on a reset; the terminals then show the size the
  >   helm stores.

### Planning spec-compliance findings carried into execution

- R-EJKGK (crates/farhelm-helm/src/ui_channel/CONTRACT.md): carry an explicit step in PR 06 updating R-EJKGK summary and
  detail to state that each accepted PUT /ui/session-query replaces the whole query (omitted fields reset) while a
  refused PUT keeps the prior query, and add a helm-side test assertion in ui_channel_tests.rs pinning omitted-field
  reset.
- Update R-KG94Z in crates/gui/farhelm-gui/src/terminal/CONTRACT.md (PR 06) to state that a reset forgets an unanswered
  terminal text-size hold (matching R-TH7YZ and R-PFA82) and add
  test:crates/gui/farhelm-gui/src/session_pane/header_tests.rs::a_reset_forgets_an_unanswered_text_size_step to its
  enforced_by.
- Manifest honesty (PR 01): add "launch-agent-options" to the [[docs]] entries for
  website/src/content/docs/docs/agents/antigravity.md, claude.md, muse.md, and pi.md in website/CONTRACT.md so all five
  per-agent pages documenting workspace-trust scope (R-DAWVX) are mapped alongside codex.md.
- Manifest honesty (PR 06): add "crates/farhelm-helm/src/tensorlake" to wire_depends in
  crates/gui/farhelm-gui/src/settings/CONTRACT.md (matching launcher/CONTRACT.md) because settings directly calls
  Tensorlake API/sandbox/recipe-build endpoints and settings/recipe_tests.rs cites R-327ED.
- Blast radius (PR 06, once the maintainer settles R-YNKQ8 / R-4PAGG): also update the five additional R-4PAGG comment
  sites carrying the deleted pre-#4216 wording — crates/gui/farhelm-gui/src/prompt.rs:364-366,
  settings/containers.rs:310, settings/tensorlake_sandboxes.rs:343, settings/recipes/editor/leaving.rs:241, and
  settings/custom_agents.rs:548 — per R-4DGJ9.

### Concern checklist answers

- **R-3BX7G: supervisor wire (messages, framing, hello, grid/direct-agent streams, stored launches):** no — all nine PRs
  are documentation, help/copy text, code/test comments, and spec-wording reconciliations; no helm-supervisor wire
  message, framing, hello, stream, or stored launch changes.
- **R-6D400: terminal and agent host wire (client tag, hello, adoption/replay, snapshots, checkpoints):** no —
  direct-agent edits in acp.rs and runtime.rs (PRs 08–09) are comment-only; no terminal-host or agent-host wire message,
  client tag, hello negotiation, adoption/replay, snapshot, or checkpoint changes.
- **R-RDJKN: release site and web (get.farhelm.io, farhelm.io, feedback endpoint):** no — website edits (PRs 01, 03)
  touch static documentation pages only; nothing changes get.farhelm.io, whats-new.json, announcements, or the feedback
  endpoint.
- **R-ZM4W8: persisted state (schema, file format, state-directory layout, stored data meaning, defaults):** no — no
  database schema, file format, state-directory layout, stored-data meaning, or default changes; PR 02 only updates
  Settings description text for an existing preference.
- **R-QMPWJ: running sessions (older-build sessions, resumed conversations, moved/deleted paths):** no — no path is
  moved or deleted and no runtime handling of sessions started by older builds or resumed conversations changes.
- **R-C5698: installer and updater layout (what installer writes, updater/uninstall reads, release publishes, older
  builds expect):** no (inspected CONTRACT/install-local.md, CONTRACT/app-updates.md, SHARED/updater-installer.md) — PR
  04 edits only one human-readable fresh-install stdout feedback hint in scripts/install.sh and
  docs/install_uninstall.md (leaving frozen scripts/fixtures/install-v0.27.0.sh untouched); nothing written, read,
  published, or expected by older installers or apps changes.
- **Path-independent: older/newer component wire/persisted format, defaults, or snapshot fixtures:** no — no wire
  message, protocol version, persisted row/file format, field default, or snapshot fixture changes
  (docs/gpui/screenshot-scenes.json changes only a scene title description from 'accepted gap' to 'known gap').
- **Path-independent: restart survival (helm, supervisor, desktop app) or running session across update:** no — pure
  docs, copy, comment, and spec-wording edits; runtime restart/update survival is untouched (R-KG94Z documents
  already-shipped UI-session reset behavior).
- **Path-independent: installer/updater layout, Mac bundle, or release site:** no — inspected CONTRACT/install-local.md
  and SHARED/updater-installer.md; PR 04 changes only a fresh-install printed hint line and docs wording, with no change
  to bundle layout, updater handoff (R-92E25), or release site.
- **Path-independent: CLI surface agents are taught or what an agent sees in its terminal:** yes (inspected
  crates/farhelm/src/agent/CONTRACT.md R-5D35T/R-0M53W/R-ZZXEG, CONTRACT/hosts-supported-setup.md R-FNKWQ,
  crates/farhelm/INTERNALS.md R-02HMA; caught by path routing) — PR 04 removes leaked internal rule IDs and symbol names
  from clap --help text on SupervisorCmd::Run and AgentCmd::Rename::title, without changing any subcommand, flag, exit
  code, HYPHEN_VALUE_HELP, or farhelm agent instructions output.
- **Path-independent: outbound connection, credential flow, trust decision, or destructive action:** no — adds no
  outbound connection, credential flow, trust decision, or destructive action; PRs 01, 02, 06, and 07 align docs, help
  copy, and spec wording with existing rules.
- **Path-independent: per-harness or per-provider branch outside AGENTS.md maps:** no — adds no per-harness or
  per-provider code branches anywhere.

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

## Decisions

### 2026-12-13: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-13 (claim d53391).
>
> ### Should the template editor escape hidden characters in custom permission flags, or should the rule stop promising it?
>
> #### Background
>
> Some Unicode characters are invisible or reorder the text around them (zero-width spaces, right-to-left overrides and
> the like). Text holding them can look different on screen from what Farhelm actually stores and later runs. The
> template editor guards against that: when a stored text field holds such a character, the field shows it escaped (as a
> visible code) and turns read-only, so what you see is what is stored. The stored value survives saves that change
> other fields, until you remove the field and add it back.
>
> The product rule for this, R-FFS9P in the Templates part of the spec, only talked about the initial prompt field. The
> review behind this plan found that the editor's code cites R-FFS9P for this escaping in every field, and the rule's
> own test is described as covering every field, while the rule's text names only the initial prompt. At planning you
> chose to widen R-FFS9P in place to cover every template editor text field. The planning question said the editor
> "already escapes hidden or direction-changing characters in every text field (name, session name, command, model,
> custom flags, and initial prompt)", and you approved new rule text on that basis.
>
> #### What execution found
>
> That premise is wrong for one field. The flags box of the Custom approvals choice, where a template stores its own
> permission flags for the agent, never escapes and never turns read-only. It shows the stored flags as typed, with only
> shell quoting, so an invisible character in a stored flag stays invisible. Nothing refuses such characters when flags
> are saved. As far as I can tell, the only way such a character gets there is typing or pasting it into a Custom flags
> box, in the template editor or in the launcher before Save as template: the command line does not set custom
> permission flags at all.
>
> Every other text field behaves as described (template name, session name, command, resume command, model, wrapper
> prefix, folder or repository, and initial prompt), with one more exception that is harmless: the effort box shown for
> a custom agent does not escape either, but the editor refuses to save a custom effort holding such a character,
> because custom efforts accept only lowercase letters, digits, hyphens and underscores.
>
> So the approved summary is false as written: it promises escaping "in any editor text field". The approved detail
> lists fields and leaves out the flags, the effort, and also the resume command, wrapper prefix and repository (which
> do escape), so the summary and the detail disagree with each other too. This plan is a documentation and comment
> cleanup, and fixing this either way departs from what you approved, so it comes back to you.
>
> Everything else in the plan is built: nine draft PRs, reviewed, waiting only on this. The R-FFS9P edit sits in the PR
> that corrects rule citations in code comments and adds the rules those comments turned out to need.
>
> #### The rule's text
>
> On main today:
>
>> Summary: R-FFS9P: The editor's initial prompt is a growing multiline box, offered when the agent supports it or none
>> is set; it says it is sent on every launch.
>>
>> Detail: The box grows with its text up to a cap and then scrolls, and is offered on the agent tab. It explains that
>> the message is sent on every launch from the template and can be edited in the launcher first; the list summary
>> mentions it. Newline and tab remain editable. Invisible formatting is shown escaped and read-only, retaining its raw
>> value through unrelated saves; removing and adding the field replaces it.
>
> As approved at planning and carried by the stack now:
>
>> Summary: R-FFS9P: The editor's initial prompt is a growing multiline box, offered when the agent supports it or none
>> is set, saying it is sent on every launch; in any editor text field, invisible formatting is shown escaped and
>> read-only and keeps its raw value through unrelated saves until replaced (R-MHSFN still refuses saving commands and
>> session names with such characters).
>>
>> Detail (heading "The editor's initial prompt and escaped text fields"): The initial prompt box grows with its text up
>> to a cap and then scrolls, and is offered on the agent tab. It explains that the message is sent on every launch from
>> the template and can be edited in the launcher first; the list summary mentions it. Newline and tab remain editable.
>> In every template editor text field (template name, session name, commands, model, folder, and initial prompt),
>> invisible formatting is shown escaped and read-only, retaining its raw value through unrelated saves (subject to
>> R-MHSFN's save refusals for session names and commands); removing and adding a field—or choosing Replace name for the
>> template name—replaces it with a fresh value.
>
> R-MHSFN is the rule that refuses saving a template whose command or session name holds such a character.
>
> #### Options
>
> **(a) Make the editor match the approved text.** A new PR on top of the stack gives the custom flags box the same
> treatment as the other fields: escaped and read-only when a stored flag holds such a character, keeping its value
> through saves that change other fields. To replace it you remove the Approvals field and add it back, as with any
> other escaped field. Optionally, the same PR also refuses saving new flags that hold such a character, the way R-MHSFN
> does for commands and session names; that is the stronger guard, since typing or pasting is the only way in. The
> approved summary stays; the detail's field list gains custom permission flags, resume command, wrapper prefix and
> repository, and notes that a custom agent's effort refuses such characters instead. Adds an editor test and a
> changelog entry. This closes a real if unlikely gap: permission flags decide what the agent may do, so they are where
> hidden text matters most. The cost is a behavior change inside a documentation plan, in a part of the editor its
> reviews did not cover, which makes the plan bigger and slower to land.
>
> **(b) Make the rule match the editor.** No behavior change. The summary's promise names its exceptions:
>
>> Summary: R-FFS9P: The editor's initial prompt is a growing multiline box, offered when the agent supports it or none
>> is set, saying it is sent on every launch; in the editor's text fields other than custom permission flags, invisible
>> formatting is shown escaped and read-only and keeps its raw value through unrelated saves until replaced (R-MHSFN
>> still refuses saving commands and session names with such characters, and a custom agent's effort never accepts
>> them).
>>
>> Detail, the field sentence: In every template editor text field (template name, session name, command, resume
>> command, model, wrapper prefix, folder or repository, and initial prompt), invisible formatting is shown escaped and
>> read-only, ... [rest unchanged]. The Custom approvals choice's flags box is the exception: it shows the stored flags
>> as typed, shell quoted, without escaping. A custom agent's effort box refuses such characters at save instead.
>
> The cost is that the spec then states the gap outright rather than closing it.
>
> **(c) Do (b) now and track (a) as a follow-up.** Same as (b) for this plan, plus a TODO entry in Plan follow-ups to
> escape (and perhaps refuse) hidden characters in custom flags later as its own change, with its own review and
> changelog entry. Once that lands, the exception comes out of R-FFS9P.
>
> Under every option the spec history entry for this change gets corrected. Today it repeats the planning premise, that
> the editor already escaped every field. Under (b) and (c) it will say the custom flags box never escaped; under (a),
> that this plan added escaping there.
>
> #### Recommendation
>
> (c). It keeps this plan what it was meant to be, a cleanup that makes the spec tell the truth, and it lands without
> new behavior that nobody planned or reviewed. The flags gap is real but old and unlikely to bite: it predates this
> plan, nothing in this plan makes it worse, and a hidden character can only get there by being typed or pasted into a
> Custom flags box. A follow-up gives it a proper fix and its own review. Pick (a) instead if you would rather close the
> gap now and accept a slower plan.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". A later change of mind is a follow-up, not a reason to stop the plan.

Decision: option (c), as recommended.

- Make the rule match the editor, with no behavior change in this plan. Use the summary and the detail sentence from
  option (b): the summary names the custom permission flags box as the field that does not escape, and notes that a
  custom agent's effort never accepts such characters; the detail lists every field that does escape (template name,
  session name, command, resume command, model, wrapper prefix, folder or repository, and initial prompt) and states the
  flags box exception and the effort box's save refusal.
- Correct the spec history entry so it no longer repeats the planning premise: it says the custom flags box never
  escaped, and that this plan documented the gap rather than closing it.
- Do not add the escaping or a save refusal for custom flags in this plan. The monitor records closing that gap (escape
  stored flags that hold hidden characters and, probably, refuse saving new ones, as R-MHSFN does for commands and
  session names) as a TODO entry for the maintainer to revisit, to be done later as its own change with its own review
  and changelog entry. When it lands, the exception comes out of R-FFS9P.

Then deliver the plan as usual.

### 2026-12-13: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-13 (claim d9fdae).
>
> ### Custom permission flags can come from an agent: may the template editor show them unescaped, against the security rule on host text?
>
> #### Background
>
> Some Unicode characters are invisible or reorder the text around them (zero-width spaces, right-to-left overrides and
> the like). Text holding them can look different on screen from what Farhelm actually stores and later runs. The
> security rule R-07RYQ (Security part) says that host-supplied text the desktop app shows outside a terminal is escaped
> so those characters are visible, "wherever the text appears and however it reached the helm".
>
> This plan is a documentation and comment cleanup. One of its fixes concerns the template editor rule R-FFS9P
> (Templates part). The editor escapes such characters in a stored text field and makes the field read-only, but R-FFS9P
> mentioned this only for the initial prompt. At planning you approved widening R-FFS9P to every template editor text
> field. Execution then found that one field never escapes: the flags box of the Custom approvals choice, where a
> template stores its own permission flags for the agent. It shows the stored flags as typed, with only shell quoting.
> The plan blocked on that. The landing monitor answered on your behalf with option (c) of that question: no behavior
> change in this plan, and R-FFS9P names the flags box as the one field that does not escape (and notes that a custom
> agent's effort box refuses such characters at save instead). Closing the gap was recorded in TODO.md's "Plan decisions
> to revisit" for later.
>
> #### What execution found since
>
> That question, and so the monitor's answer, rested on a premise that turns out to be wrong. It said a hidden character
> could only get into custom flags by someone typing or pasting it, because the farhelm command line never sets custom
> flags. The command line still never sets them, but an agent does not need it: it can send the template create or edit
> request to the helm itself, that request has a field for custom flags, and the helm accepts any character there except
> NUL. So stored custom flags can be host-supplied text, which is exactly what R-07RYQ covers.
>
> Two things mitigate it today, neither fully:
>
> - The approval card for an agent's template write shows the flags escaped.
> - A host whose "Run farhelm commands from this host without asking" setting is on skips that card for template writes
>   (custom flags are not among that setting's exceptions, which are host changes, wrapper prefixes and new
>   environments). After that, the template editor is the one place that shows them unescaped: the Templates list, the
>   launcher's flags box when you launch from the template, and the session's details afterwards all spell hidden
>   characters out.
>
> So the R-FFS9P text from the monitor's answer would state, in the Templates part, an exception that R-07RYQ does not
> allow. Making the two rules agree means either changing what R-07RYQ promises or changing the editor. A change to what
> a security rule promises needs your own decision; the landing monitor cannot make it for you. The fix to R-FFS9P is in
> a draft PR that also corrects rule citations in code comments (#5397). Everything else in the plan is built and
> reviewed: nine draft PRs, waiting only on this. None of them changes how the editor behaves today.
>
> #### R-07RYQ today
>
>> Summary: Host-supplied text the GUI shows outside a terminal is escaped so invisible and direction-changing
>> characters are visible, accessible names included; raw terminal output is exempt, a directly integrated agent's
>> transcript is not.
>>
>> Detail: This holds wherever the text appears and however it reached the helm (example: a model name saved into a
>> template from a cloned session). [Then the exceptions for raw terminal output and for a directly integrated agent's
>> surface, unchanged by any option below.]
>
> #### Options
>
> **(1) Close the gap in this plan (recommended).** A new PR on top of the stack makes the custom flags box behave like
> the other fields: when a stored flag holds such a character, the box shows it escaped and read-only and keeps its
> value through saves that change other fields; to replace it you remove the Approvals field and add it back, as with
> any other escaped field. (The launcher's flags box already spells such characters out but stays editable; this option
> follows the other template editor fields instead, so a stored value cannot be half-edited.) R-FFS9P then says what you
> approved at planning, escaping in every editor text field, with the detail listing every field (template name, session
> name, command, resume command, model, wrapper prefix, folder or repository, custom permission flags, initial prompt)
> and noting that a custom agent's effort box refuses such characters at save instead. R-07RYQ is untouched. The PR gets
> an editor test and a changelog entry, and removes the "Plan decisions to revisit" entry it settles. Refusing new flags
> that hold such characters when they are saved (the way rule R-MHSFN refuses them in commands and session names) would
> be a stronger guard, but it is a new refusal that agents and people could hit, so this option leaves it out unless you
> ask for it. Cost: a behavior change, and its review, inside a documentation plan, so the plan takes longer to land.
>
> **(2) Accept the gap explicitly, as the monitor's answer did, and say so in the security rule too.** No behavior
> change. R-FFS9P takes the monitor's text (the flags box is the exception), and R-07RYQ's detail gains an exception:
> "The template editor's Custom approvals flags box shows stored flags unescaped (R-FFS9P)." The spec history says
> agents can supply those flags. The "Plan decisions to revisit" entry stays as the follow-up that removes both
> exceptions. Cost: the security rule then states a known hole. An agent on a host where commands run without asking can
> store flags whose hidden characters make the template editor show something other than what runs. Farhelm treats every
> launch with custom flags as YOLO, so that agent cannot start such a session itself unless the host also has "Start
> YOLO sessions without asking" on; on a host with only the run-commands setting, a template write is how it gets flags
> of its choosing in front of a person, who then launches them after a YOLO question. The hole is narrow (the launcher,
> the list and the session details all show the characters), but it sits exactly where a person reviews a template's
> flags.
>
> **(3) Leave R-FFS9P's escaping wording out of this plan.** R-FFS9P keeps main's text, which describes escaping only
> for the initial prompt and is true. The rest of the plan lands, and the "Plan decisions to revisit" entry becomes the
> place where the flags box gets fixed and R-FFS9P widened. Cost: one of the four spec gaps the plan's triage outcome
> asked to fix stays open. The editor's code comments keep citing R-FFS9P for escaping in every field, which the rule
> does not say, and the editor's existing conflict with R-07RYQ stays unrecorded in the spec.
>
> #### Recommendation
>
> (1). It is what you approved at planning, it brings the editor in line with the security rule instead of writing a
> hole into it, and it is a small, contained change to one box. Pick (2) if you would rather keep this plan free of
> behavior changes and accept the documented hole until the follow-up lands, or (3) if you want neither a behavior
> change nor a security rule edit here.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". A later change of mind is a follow-up, not a reason to stop the plan.

Decision: option (1), as recommended. This replaces the earlier answer (option (c) of the previous question), which
rested on the premise that only typing or pasting could put hidden characters into custom flags.

- Add a PR on top of the stack that makes the template editor's Custom approvals flags box behave like the other escaped
  fields: when a stored flag holds an invisible or direction-changing character, the box shows it escaped and read-only
  and keeps the stored value through saves that change other fields; removing the Approvals field and adding it back
  replaces it. Give it an editor test and a changelog fragment.
- Do not add a save refusal for new flags holding such characters in this plan.
- R-FFS9P says what was approved at planning, escaping in every template editor text field, with the detail listing
  every field (template name, session name, command, resume command, model, wrapper prefix, folder or repository, custom
  permission flags, initial prompt) and noting that a custom agent's effort box refuses such characters at save instead.
  Drop the flags-box exception from the earlier answer. Leave R-07RYQ unchanged.
- Correct the spec history entry so it says the flags box did not escape before and that this plan added it.
- The PR removes the TODO.md "Plan decisions to revisit" entry about leaving custom flags unescaped, which this settles.
  The monitor records the calls made here (the behavior change inside this plan, and leaving the save refusal out) as a
  new entry in that section.

Then deliver the plan as usual.
