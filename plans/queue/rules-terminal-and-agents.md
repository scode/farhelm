# Rule texts: terminal, uploads and agents

Nothing changes in the app. Thirty places where Farhelm's written rules about terminals, uploads, Settings and agents
were wrong, incomplete or contradicted each other are corrected, so that nobody "fixes" the app to match a wrong rule.

## Goal

Farhelm behaves exactly as before. Afterwards the rules say, each in the rule that governs it:

- **Terminal:** the closed list of accepted differences names the four rare cases the maintainer added, and earlier
  output is kept but can't be scrolled to while a running program shows its full-screen display.
- **Uploads and lost connections:** the attachment limit's summary names what the refusal tells the user; a cut-off
  attachment is reported by name, as an exception to the general notice; and a connection drop doesn't stop the clock
  that forgets a terminal's faults.
- **Settings:** closing doesn't wait for a recipe's deletion and doesn't ask about that recipe's unsaved edits, and why
  losing them is accepted. The project's tooling lists the security and sandbox rules that a Settings change touches.
- **Dialogs and help:** the Rename shortcut is a listed exception to where focus returns, Enter retries a refused action
  only once the refusal is on screen, only one rule says when a waiting announcement opens, the submenu rule cites tests
  that check it, and the rules use the Welcome link's and the version hover's present words.
- **Agents asking the helm for things:** the limits on template names are stated, a link opened twice after a lost
  answer is accepted, the list of messages a supervisor may push to the helm is complete, and only managed-checkout
  creates promise to find their first attempt before reading settings.
- **Agents and their processes:** an unavailable model or effort is a warning, the parent correction is unproven for
  Grok Build 2.x, the two rules about a missing socket file no longer disagree, the saved-screen rule says what the
  reader really checks, and the terminal host's document gives the right read limit.
- **Security, approvals and consent:** both credential size limits are written down, the product promise about
  permission questions names the details that aren't shown, the missing warning on Linux is an accepted gap, the link
  warning is described as catching common disguises only, and the consent for deleting a failed session matches the app.
- `python3 -B scripts/spec-for check` and `python3 scripts/check-agents-md.py` pass on every PR.

## Outcomes

All are `fix spec`, and every entry says "No code change". None has a size gate.

- `wide-character-over-erased-half-vanishes.md`, PR 1: add to the closed list that writing over a half-erased wide
  character can blank it until the program redraws.
- `clipboard-write-naming-two-selections-lost.md`, PR 1: add that a clipboard request naming several targets counts by
  its first one only.
- `cut-wide-character-blanks-left-neighbor.md`, PR 1: add that cutting a wide character can blank its left neighbor
  until the program redraws.
- `insert-mode-blanks-character-before-cursor.md`, PR 1: add that insert mode with a wide character at the right edge
  can blank the character before the cursor until the program redraws.
- `scrollback-rule-contradicts-full-screen.md`, PR 1: say that earlier output is kept but can't be scrolled to while a
  running program shows its full-screen display.
- `trailing-r-pryfd-summary-omits-warning-fields.md`, PR 2: name the refused count, the free slots and the checked or
  queued items in the summary.
- `reset-upload-report-rules-conflict.md`, PR 2: state the exception for uploads in both rules, coordinated with
  `keep-dictated-speech`.
- `fault-count-forgotten-while-link-down.md`, PR 2: add that a drop in between doesn't stop the clock, with the reason.
- `close-rule-omits-recipe-delete-exception.md`, PR 3: say in the internal rule that a recipe's deletion is the
  exception.
- `close-during-recipe-delete-drops-edits.md`, PR 3: state the exception in both rules with its reason, that the user
  has just agreed to delete the whole recipe.
- `trailing-settings-split-drops-security-and-tensorlake-routing.md`, PR 4: add the missing entries to the four
  manifests.
- `trailing-r-dk175-omits-r-jv4t2-exception.md`, PR 5: add the Rename shortcut to the exceptions, and say in its own
  rule that it is one.
- `submenu-hover-rule-cites-placement-test.md`, PR 5: cite the hover tests instead, after checking that they cover the
  rule.
- `announcement-wait-rules-contradict.md`, PR 5: remove R-QKS1Y or reword it to what R-6MZVY says.
- `trailing-spec-rules-stale-after-5669-wording.md`, PR 5: name the link as it is now in both rules, and say that the
  version highlights when a newer one is ready to restart into.
- `trailing-r-mt5qx-dropped-template-name-bounds.md`, PR 6: state the count, length and character limits in the detail.
- `open-url-lost-answer-says-retry-free.md`, PR 6: state in both rules that a link opened twice after a lost answer is
  accepted.
- `upward-message-rule-omits-tunnels.md`, PR 6: add the missing message to each list, or point the documentation at the
  rule.
- `keyed-retry-rule-promises-too-much.md`, PR 6: limit the rule to managed checkouts, drop the replacement identity
  sentence, and correct the comment.
- `trailing-r-a6jec-summary-reverted-unsupported-setting-exception.md`, PR 7: add the exception to the summary and name
  the model in the detail sentence about effort.
- `grok-build-parent-correction-untested.md`, PR 7: say that the tests cover only the old Grok and the current one is
  unproven, or add a test on an unverified process tree.
- `missing-socket-rules-contradict.md`, PR 7: say that the startup check makes no process search, and limit the other
  rule to what connecting to a socket decides.
- `snapshot-reader-accepts-impossible-cells.md`, PR 7: narrow the rule to what the version 1 reader checks.
- `terminal-host-spec-read-limit-off-by-one.md`, PR 8: correct the sentence in `crates/terminal-host/SPEC.md` and the
  comment: one more byte is read to detect oversize input.
- `trailing-r-53q3v-omits-refusal-wait.md`, PR 9: add the condition, or point at the rule that has it.
- `trailing-r-yrx91-dropped-github-token-4096-bound.md`, PR 10: put both limits, 1 MiB and 4096 bytes, back into the
  detail.
- `trailing-raw-input-approval-spec-conflict.md`, PR 11: name the exception in the product promise and point to the
  detailed rule. The entry gives an alternative, which is this plan's one question.
- `trailing-linux-remote-loopback-link-unwarned.md`, PR 12: accept the gap until the Linux tunnel work in `TODO.md`, and
  correct the comment of the test that covers it.
- `dot-lookalikes-missing-from-table.md`, PR 13: add one sentence: the link warning catches common disguises only, will
  sometimes miss one or warn about an honest link, and reports of further ones aren't wanted, because the address shown
  on hover is what counts. No characters are added.
- `trailing-r-1p2zg-contradicts-ended-direct-error-delete.md`, PR 14: reword the clause to "unless its row shows a
  directly integrated agent's Error whose agent is not shown as ended".

The entries in `TRIAGE_OUTCOMES.md` under these headings hold the decisions in full and are binding.

## Decisions already made

The maintainer's, all of 2026-12-24:

- Wrong and contradicting rule texts are corrected ("Correct them all"). Where a rule and the app disagree and the app
  looks wrong, it comes back as a question.
- Four behaviors here are accepted and written into the rules with the reason: the fault count, the recipe edits, the
  link opened twice, and the unwarned link on Linux ("Change two in the app, accept the rest").
- The four rare terminal cases join the list of accepted differences.
- Of the findings about disguised links, only the one sentence remains ("Go with the council."). It covers missed
  disguises and false alarms alike.
- Tests that need new machinery aren't built.

The planner's:

- **Grok Build 2.x is called unproven rather than tested.** A test would rest on a process tree nobody has recorded, and
  could pass while the switch back never works.
- **R-QKS1Y is removed, not reworded.** The outcome allows both. R-6MZVY already says all of it, and two rules about one
  fact are how the contradiction arose. No dialog can keep a batch from opening; only the user acting first can.
- **The documentation of the protocol crate's `PROTOCOL_VERSION` points at R-V4HZN** instead of keeping its own list, so
  the two can't drift apart again.
- **The model or effort is named in R-A6JEC's summary**, not "one", because a permission mode the agent lacks fails a
  Guarded launch (R-3CZP5).
- **The warning rule covers no hover mistakes other than the warning.** The address on hover must stay right, so reports
  that it is wrong remain welcome; R-6KVKF's sentence is only about the warning.
- **Rule texts of one product area share a PR**, at most five findings each. For text without code, the area stands for
  "the same code" in the maintainer's rule about sharing PRs, as in the other plans that only correct rule texts.
- **Rules about credentials, approvals, consent and link trust get a PR each** (9 to 14), and so do the manifests (PR 4,
  which changes what later reviews read) and the terminal host (PR 8, which has its own change policy).
- "When a directly integrated agent asks for permission and also sends details that Farhelm can't show, should the
  question say so?" The maintainer's answer (2026-12-24): "No, only write it in the rule". PR 11.
- On 2026-12-24 the maintainer approved the new wording of these rules as quoted under "Spec compliance": R-PT2FR,
  R-2N7QS, R-EYM56, R-DK175, R-JV4T2, R-53Q3V, R-YRX91, R-N40W8, R-47Y29, R-6KVKF, R-1P2ZG.

## Implementation outline

Every PR is typed `docs`, changes no compiled code and needs no changelog fragment. "Spec compliance", "Must change",
gives each new text in full. Start from the text then on `main`, make only this plan's change and keep other plans'
words. Add a dated history entry naming the outcome only for a newly accepted behavior (the four terminal cases, the
fault count, the recipe edits, the link opened twice, the Linux link, the limits of the link warning), for a change to a
rule whose history records the maintainer's confirmation, and for R-QKS1Y's removal (`retired: R-QKS1Y`). Changes
decided together share an entry. It goes to `spec-lore/HISTORY.md` for `CONTRACT/`, `spec-lore/crates/HISTORY.md` for
`crates/SHARED/`, and otherwise the module's file under `spec-lore/crates/`. A corrected label, or a summary brought in
line with its own detail, gets none, whatever the rule's history. No PR adds a test, since none changes behavior.
Validation is `python3 -B scripts/spec-for check`, `python3 scripts/check-agents-md.py` and `cargo fmt --check` where a
Rust comment changes; no test suite runs.

- **PR 1, terminal.** `CONTRACT/terminal-core.md`: R-PT2FR's list and R-DQE5Y. The behavior is `hides_primary_history`
  in `crates/gui/farhelm-grid-model` and the vendored emulator; neither is touched.
- **PR 2, uploads and lost connections.** R-PRYFD, R-2N7QS, R-EYM56 and R-QN2WF. The module documentation of
  `crates/gui/farhelm-gui/src/terminal/attached.rs` already describes the clock. The terminal contract is exactly at its
  15.0 KB budget, so its front matter gains an `[[allowance]]` with `file = "CONTRACT.md"`, `kind = "size"` and the
  reason "the accepted gap in when a protocol-fault count is forgotten (R-QN2WF), with its reason, takes the file just
  past 15.0 KB; it had no room left". Leave it out if the file has room by then, and widen an existing one.
- **PR 3, closing Settings.** R-4EZSC, R-NS0X3 and R-H6N07, matching `asks_before_leaving` in
  `crates/gui/farhelm-gui/src/settings/recipes/editor/leaving.rs` and its test
  `a_close_while_the_delete_is_out_closes_at_once`. Add that test to the `enforced_by` of R-NS0X3 and R-H6N07.
- **PR 4, Settings manifests.** Under `crates/gui/farhelm-gui/src/settings/`, skipping any entry already there:
  - `CONTRACT.md`: `implements_rules` gains R-1E8H3, R-8YYQY and R-VYXY7.
  - `ntfy/CONTRACT.md`: `implements_rules` gains R-NBT3T.
  - `credentials/CONTRACT.md`: `depends` gains `crates/gui/farhelm-gui/src/settings/tensorlake`, `wire_depends` gains
    `crates/farhelm-helm/src/tensorlake`, and `implements` gains `tensorlake-hosts`.
  - `recipes/CONTRACT.md`: `implements` gains `tensorlake-hosts`, whose pin R-QRKZW (and any other pin of that part)
    then leaves `implements_rules`, which gains R-DP4DG.
  - Rules are pinned rather than the whole `security` part, because these modules honor only a few of its rules. Confirm
    with `python3 -B scripts/spec-for` on `settings/ntfy.rs`, `settings/choices.rs`, `settings/credentials.rs` and
    `settings/recipes.rs` that each named rule is now listed.
- **PR 5, focus, menus and help texts.** R-DK175, R-JV4T2, R-PQ8Y1, R-B54V2, R-RGF7Y and R-VCW6N, and R-QKS1Y goes. Both
  tests R-PQ8Y1 gets were read: the first shows that hovering the menu does nothing while a question is the top layer,
  the second that hovering a sibling in the parent replaces the submenu. Quick-launch naming and automatic announcements
  also end in the terminal, but the user didn't open them, so they are no exceptions to R-DK175.
- **PR 6, agent requests and retries.** R-MT5QX (`AGENT_TEMPLATES_CAP`, `TEMPLATE_NAME_CAP`), R-8K281, R-66SF7, R-V4HZN
  and R-58387. Two comments:
  - `crates/farhelm-proto/src/lib.rs`, documentation of `PROTOCOL_VERSION`: from "There is no supervisor-to-helm push
    channel" to "post-write wake.", say instead that there is no supervisor-to-helm push channel except for the messages
    `crates/SHARED/agent-relay.md`, R-V4HZN, lists. Keep the reasons for `AgentRequest` and `TcpTunnelAccepted`, as
    examples, and the sentence about what the helm learns by drain. Events on a channel the helm opened, such as
    `Detached`, are no push channel.
  - `crates/farhelm-helm/src/sessions.rs`, `fresh_create_request_identity`: drop the sentence that starts "Replacement
    wraps this encoding with its source id".
- **PR 7, supervisor.** R-A6JEC, R-5JY58, R-HR1TV, R-HQRVS and R-2YXHK. The code they describe is `confirm_with_process`
  in `crates/farhelm-supervisor/src/hosts/client.rs`, `by_named_socket` in
  `crates/farhelm-supervisor/src/service/core/host_handover.rs` and `Reader::cell` in
  `crates/farhelm-terminal-emulator/src/snapshot/v1/wire.rs`. Leave version 1's code and documentation alone.
- **PR 8, terminal host.** One sentence in `crates/terminal-host/SPEC.md` and the comment on `MAX_SPEC` in
  `crates/terminal-host/src/protocol.rs`, which takes the words the agent host's `MAX_SPEC` comment has. That crate's
  change policy asks every PR which client need it serves: this one changes no behavior, byte or fixture, and its PR
  description says so and that it corrects what a client author reads.
- **PR 9, retry after a refusal.** R-53Q3V takes the condition R-VMEW7 has.
- **PR 10, credential size limits.** R-YRX91, from `MAX_FILE_BYTES` and `MAX_SYNCED_GITHUB_TOKEN_BYTES`.
- **PR 11, details a permission question doesn't show.** R-N40W8 gets the exception R-2G0T3 already states. The
  maintainer chose to state the gap in the rule only, so the question itself doesn't change.
- **PR 12, localhost links on Linux.** R-47Y29, and the documentation of the test
  `a_loosely_spelled_loopback_link_opens_directly_where_loopback_is_right` in
  `crates/gui/farhelm-gui/src/terminal/attached/tests.rs`. It should say that a local session's link names the right
  machine, and that off a Mac every loopback link opens directly, a remote session's too, as R-47Y29's accepted gap. The
  test has no remote session off a Mac, and the text must not claim one.
- **PR 13, link warnings.** R-6KVKF. The table in the code stays as it is.
- **PR 14, consent for deleting a failed session.** R-1P2ZG's last sentence.

Uncertain: whether a real Grok Build runs its shell tool below the outer backend. If somebody records a process tree
that shows the switch back can't work, that is a new finding, not work for this plan.

## PR stack

| #  | Bookmark                   | Findings                                                                      | Size | Rule files                                                                                                                                                      |
| -- | -------------------------- | ----------------------------------------------------------------------------- | ---- | --------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1  | `01-terminal-texts`        | four `R-PT2FR` cases, `scrollback-rule-…`                                     | 25   | `CONTRACT/terminal-core.md`                                                                                                                                     |
| 2  | `02-uploads-and-resets`    | `trailing-r-pryfd-…`, `reset-upload-…`, `fault-count-…`                       | 25   | `CONTRACT/attachments.md`, `CONTRACT/helm-connection.md`, GUI `terminal/CONTRACT.md`                                                                            |
| 3  | `03-settings-close`        | `close-rule-…`, `close-during-…`                                              | 20   | GUI `settings/INTERNALS.md`, `CONTRACT/settings-and-preferences.md`, `CONTRACT/environments-recipes.md`                                                         |
| 4  | `04-settings-manifests`    | `trailing-settings-split-…`                                                   | 10   | four manifests under GUI `settings/`                                                                                                                            |
| 5  | `05-focus-menus-help`      | `trailing-r-dk175-…`, `submenu-…`, `announcement-…`, `trailing-spec-rules-…`  | 30   | `CONTRACT/keyboard-focus.md`, `desktop-chrome-and-ui.md`, `feedback-announcements-help.md`, `session-view.md`; GUI `layers/CONTRACT.md`, `desktop/INTERNALS.md` |
| 6  | `06-agent-requests`        | `trailing-r-mt5qx-…`, `open-url-…`, `upward-…`, `keyed-…`                     | 40   | `crates/SHARED/agent-relay.md`, helm `sessions/CONTRACT.md`                                                                                                     |
| 7  | `07-supervisor-texts`      | `trailing-r-a6jec-…`, `grok-build-…`, `missing-socket-…`, `snapshot-reader-…` | 35   | supervisor `direct_agent/CONTRACT.md`, `hosts/CONTRACT.md`, `host_handover/INTERNALS.md`; `CONTRACT/harness-grok.md`; emulator `INTERNALS.md`                   |
| 8  | `08-terminal-host-limit`   | `terminal-host-spec-…`                                                        | 5    | `crates/terminal-host/SPEC.md`                                                                                                                                  |
| 9  | `09-retry-after-refusal`   | `trailing-r-53q3v-…`                                                          | 6    | GUI `prompt/CONTRACT.md`                                                                                                                                        |
| 10 | `10-credential-limits`     | `trailing-r-yrx91-…`                                                          | 5    | `crates/farhelm-proto/CONTRACT.md`                                                                                                                              |
| 11 | `11-unshown-details`       | `trailing-raw-input-…`                                                        | 8    | `CONTRACT/direct-agents.md`                                                                                                                                     |
| 12 | `12-linux-localhost-links` | `trailing-linux-…`                                                            | 12   | `CONTRACT/open-url-and-tunnels.md`                                                                                                                              |
| 13 | `13-link-warning-limits`   | `dot-lookalikes-…`                                                            | 10   | `CONTRACT/terminal-links.md`                                                                                                                                    |
| 14 | `14-failed-session-delete` | `trailing-r-1p2zg-…`                                                          | 5    | supervisor `sweep/CONTRACT.md`                                                                                                                                  |

Sizes are changed lines without the bookkeeping and history entries.

## Dependencies

None.

Shared text only, in either order:

- `keep-dictated-speech` adds its own exception to R-2N7QS and R-EYM56 (PR 2). Its text says "One exception"; whichever
  plan lands second makes that fit two.
- `restart-finds-the-conversation` changes another clause of R-MT5QX (PR 6).
- `direct-approvals-show-the-action` and `direct-history-survives-restart` change other sentences of R-A6JEC (PR 7).
- `deletes-finish-or-say-why` and `agents-start-behind-wrappers` change other sentences of R-1P2ZG (PR 14).
- `settings-pages-keep-edits`, `replaced-key-keeps-sandboxes`, `recipes-and-containers-settings`,
  `always-ask-before-hidden-loss` and `rules-reach-their-code` edit the manifests of PR 4; the first two add one of its
  entries.
- `tests-installer-and-app` changes R-VCW6N's test list (PR 5).
- `direct-agent-codex` changes other sentences of R-N40W8 (PR 11).
- `terminal-links-open-whole` leaves the sentence of PR 13 to this plan.

## How to run this plan

### Checkout and working log

This plan runs in a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace that
contains the session's working directory (a `.git` file counts as well as a directory). Confirm that one of its remotes
points at that repository before anything else. When it does not, stop, write nothing, and say that the plan has to be
started from a checkout of the project. Every project path here is relative to that checkout's root.

The plan is picked, claimed, resumed, blocked, delivered and closed as `plans/.agents/executing.md`, "Executing one
plan", describes, and that file wins over this section where they differ. The working log is `log.md` in the record
`plan/rules-terminal-and-agents`: after claiming the plan, find its directory with
`cargo xtask records path plan/rules-terminal-and-agents`, then invoke the `agent-resumeable` skill with that file's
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
when it resumes, never on another plan's PRs. Bookmarks are `plan/rules-terminal-and-agents/<nn>-<short-name>`. Never
mark a PR ready and never merge one. Correct a PR by rewriting it, also when an earlier run built it, never by stacking
a correction on top.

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
`farhelm-plan-rules-terminal-and-agents-watchdog.json` in the parent directory of the executing checkout, never in the
record. Watch the checkout, the home directory, `/tmp`, the status file's directory, the session's scratch directory,
and any build directory on another filesystem, every 60 seconds, at the script's default alert levels. Run its `check`
before every new workload. Record the handles in the log, and stop the watchdog when the plan closes.

### Done

Every PR in the stack exists as a draft and has passed its review gate, every outcome listed above is settled in one of
them, and the latest `## Decisions` entry, if there is one, is satisfied. Delivering the report is the executor's
closing step, not part of the goal.

## Spec compliance

The review at execution (`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11) checks the work against
these lists, and `.agents/spec-compliance-review.md`, "Repeating a review", decides when it runs again. A rule change
that is not listed here and needs the maintainer is a block.

### Must honor

- R-STXSN: a module rule and a product part agree, and the product part governs.
- R-SMCM7, R-4DGJ9, R-F64VS (`INTERNALS.md`): a change to a maintainer-confirmed rule goes into history, and the rules
  that cite it stay in step.
- R-DYVZK, R-EDBS2, R-6YTCT: a cut-off upload is reported by name. PR 2 follows them.
- R-SWM7Z, R-97RYH, R-KD04V: the general notice still covers every other action.
- R-1S9PD, R-MQ6EB: the attachment limit and its layout. Unchanged.
- R-CAP7W: full terminal fidelity within the limits R-PT2FR lists.
- R-PGWZB: how pasted and dropped files reach a session.
- R-MGAHC, R-13JEK, R-48NJ4: the terminal's and the chat's fault handling. Unchanged.
- R-NR1D5, R-DBKX9, R-KF51V, R-6ZTX0: what a close of Settings waits for, and what a recipe's deletion does meanwhile.
- R-ZQNZD, R-M8STH, R-RDWSH, R-W310D, R-GSGD4, R-JAXZF: the other places where focus goes elsewhere.
- R-56JNK: focus in a submenu opened by hover.
- R-JRY5B, R-VG59V, R-YCZ4C: the update pill and the version hover's other words.
- R-VMEW7, R-HJR7J, R-8E0C9, R-45WFZ, R-GYPW2: what follows a refused question. PR 9 repeats R-VMEW7's condition.
- R-6MZVY, R-ZQ22V, R-MVTNR, R-35JH4, R-GF2M4: when announcements are looked at and opened.
- R-N51DP, R-RNE2D, R-37Z8X, R-QDESX, R-AHEN3, R-MBTTZ, R-56C4C, R-8GDN4, R-J8027: host names, link requests, tunnels
  and notify on the relay.
- R-9XRNS, R-WS66A, R-WAKXR, R-ND66R, R-811C1, R-HNG9K, R-CZKAR, R-3VCPS, R-M0BRM, R-FG7RX, R-P845M, R-Z29RZ: what a
  repeated create gets, and Replace's veto.
- R-ZE9PQ, R-3CZP5: an unavailable model or effort warns, and Guarded that can't be had fails.
- R-WCS3E, R-ZWC3B, R-P5SW6: Grok Build 2.x is the only Grok for new launches; how its reports are proven.
- R-EQ4P1, R-ESHTV, R-T7MEZ, R-BXHPM: outside removal of a socket is unsupported, and what connecting and removing
  decide.
- R-06A3M, R-NCAFY, R-1PMHJ, R-DK22X: how the hosts of tabs and directly integrated agents are found at startup.
- R-4QTDA, R-N3SAM, R-HJRFR: a saved screen is untrusted, and version 1 never changes.
- R-65S99, R-66XZH, R-906SP, R-B3W16, and the change policies of `crates/terminal-host/SPEC.md` and R-D5JYH: PR 8
  changes no behavior or bytes and no fixture.
- R-FPK9Y, R-Q5FB2, R-EAJ19, R-4FXJF, R-TD045: the credential limits and how files are delivered. Unchanged.
- R-2G0T3, R-K9N6P: which details a permission question shows. Unchanged.
- R-EAST9, R-RN9SB, R-34JY5, R-SZ05K, R-99F5K, R-8QWNH, R-2VP7A: the Mac's link protection and what Linux has.
- R-EFMN6, R-7ED6A, R-4F29C: the hover shows the real address, and the warning compares what it compares today.
- R-KDK57, R-399SH, R-5939G, R-P529B, R-9953G, R-0RC7R, R-9BG71, R-JTD92: consent when a failed session is deleted.
- R-765KA: a narrow exception stated where it applies is enough, so rules not listed below stay as they are.

### Must change

Quoted text not shown stays as it is. "The exact words go to the maintainer" means that the outcome settles the change
and the maintainer approved the wording on 2026-12-24.

- **R-PT2FR** (`CONTRACT/terminal-core.md`), PR 1. Follows from the outcome; the exact words go to the maintainer. The
  maintainer confirmed this list on 2026-11-21 and chose on 2026-12-24 to add these four. The summary stays.

  Detail, current:

  > The terminal need not match xterm in these rare modes, decorations, chords and wide-character edge cases: only the
  > oldest X10 mouse mode; overline via SGR 53; AltGr held with Shift+Enter; copying across a wide character cut by a
  > selection edge; deleting or inserting characters starting at a wide character's spacer column (DCH or ICH); and
  > lines wrapped over a thousand rows. The list is the whole set of accepted divergences, not examples.

  Detail, proposed:

  > The terminal need not match xterm in these rare modes, decorations, chords, clipboard requests and wide-character
  > edge cases: only the oldest X10 mouse mode; overline via SGR 53; AltGr held with Shift+Enter; a clipboard request
  > (OSC 52) that names several targets, which counts by its first one only; copying across a wide character cut by a
  > selection edge; deleting or inserting characters starting at a wide character's spacer column (DCH or ICH); writing
  > over a half-erased wide character, which can blank the character written there until the program redraws it; cutting
  > a wide character at the right edge, by narrowing the terminal under a full-screen program or by inserting characters
  > before it, which can blank its left neighbor until the program redraws; inserting in insert mode (IRM) with a wide
  > character at the right edge, which can blank the character before the cursor until the program redraws; and lines
  > wrapped over a thousand rows. The list is the whole set of accepted divergences, not examples.

- **R-DQE5Y** (`CONTRACT/terminal-core.md`), PR 1. Follows from the outcome.

  Summary, current:

  > Scrollback stays while a full-screen program shows and after it exits; how the program ended shows below the last
  > row; every retained line and the lost-output notice can be scrolled to.

  Summary, proposed:

  > Scrollback stays while a full-screen program shows and after it exits, but cannot be scrolled to while a running
  > program shows its full-screen display; how the program ended shows below the last row; otherwise every retained line
  > and the lost-output notice can be scrolled to.

  Detail, current:

  > Every retained line can still be scrolled to and selected, including the history above a full-screen program's final
  > frame. The notice of lost output can also be reached by scrolling.

  Detail, proposed:

  > While a running program shows its full-screen display, earlier output and the notice of lost output are kept but can
  > be neither scrolled to nor selected, as terminals normally do. Once the program leaves that display or ends, every
  > retained line can be scrolled to and selected again, including the history above a full-screen program's final
  > frame, and the notice can be reached by scrolling.

- **R-PRYFD** (`CONTRACT/attachments.md`), PR 2. Follows from the outcome. The detail already says this and stays.

  Summary, current:

  > A directly integrated agent's prompt accepts at most 32 attachments, counting existing chips and in-flight uploads;
  > a drop or paste that exceeds the remaining slots is refused whole before uploading any file, with a visible warning.

  Summary, proposed:

  > A directly integrated agent's prompt accepts at most 32 attachments, counting existing chips and outstanding uploads
  > (those being checked or queued included); a drop or paste that exceeds the remaining slots is refused whole before
  > uploading any file, with a visible warning that says how many files were refused and how many slots were free.

- **R-2N7QS** (`CONTRACT/helm-connection.md`), PR 2. Follows from the outcome; the exact words go to the maintainer. It
  records the exception R-EDBS2 and R-6YTCT already require. `keep-dictated-speech` adds an exception for dictated
  recordings to the same summary and detail. Whichever lands second keeps both exceptions, and neither text may then say
  "one exception".

  Summary, current:

  > No action tracks its own fate across a reset, and there is no per-action report that an outcome is unknown.

  Summary, proposed:

  > No action tracks its own fate across a reset, and there is no per-action report that an outcome is unknown, except
  > for an attachment upload, which is reported by file name (detail).

  Detail, current:

  > Beyond R-SWM7Z: the generic notice is the only report of what a break did to actions in flight.

  Detail, proposed:

  > Beyond R-SWM7Z: the generic notice is the only report of what a break did to actions in flight. Exception: an
  > attachment upload the break cut off is also reported after the reset, naming the file and saying whether it was sent
  > (`crates/gui/farhelm-gui/src/terminal/INTERNALS.md`, R-6YTCT), because an attachment never disappears silently
  > (R-EDBS2).

- **R-EYM56** (`CONTRACT/helm-connection.md`), PR 2. Follows from the outcome; the exact words go to the maintainer.
  Same exception as R-2N7QS. `keep-dictated-speech` adds "A dictated recording is kept instead (R-MC1DX)." Keep both.
  The rule has no detail text today; this adds none.

  Summary, current:

  > A file transfer still in flight when the window resets is covered by the generic notice.

  Summary, proposed:

  > A file transfer still in flight when the window resets is covered by the generic notice. An attachment upload is
  > also reported by file name (R-2N7QS).

- **R-QN2WF** (`crates/gui/farhelm-gui/src/terminal/CONTRACT.md`), PR 2. Follows from the outcome. The file is at its
  size budget, so PR 2 also adds a size allowance to its front matter (see the outline).

  Summary, current:

  > A protocol-fault restart that stays live for 15 s with no fault has its fault count forgotten.

  Summary, proposed:

  > A protocol-fault restart that stays live for 15 s with no fault has its fault count forgotten; a connection drop in
  > between does not stop that clock (detail).

  Detail, current:

  > A restart that stays live for 15 s (`FAULTS_FORGOTTEN_AFTER` in `chrome.rs`) with no fault has its protocol-fault
  > count forgotten.

  Detail, proposed:

  > A restart that stays live for 15 s (`FAULTS_FORGOTTEN_AFTER` in `chrome.rs`) with no fault has its protocol-fault
  > count forgotten. A connection drop in between does not stop the clock, so time spent disconnected can count, but
  > going live again starts it anew. Accepted: each retry still waits its rung (R-MGAHC), and the only cost is that the
  > error with Reconnect shows later, or not at all while such drops and faults keep alternating.

- **R-4EZSC** (`crates/gui/farhelm-gui/src/settings/INTERNALS.md`), PR 3. Follows from the outcome.

  Summary, current:

  > A close asked while a form's save, Test, Clear or editor Delete, a switch's save, the close's own save sequence, or
  > a configuration export or import inspection is out waits instead of asking, and resumes only after the form's
  > follow-up updates.

  Summary, proposed:

  > A close asked while a form's save, Test, Clear or editor Delete (except a recipe's, R-NR1D5), a switch's save, the
  > close's own save sequence, or a configuration export or import inspection is out waits instead of asking, and
  > resumes only after the form's follow-up updates.

  Detail, current:

  > A close asked while a form's save, Test, Clear or editor Delete, a switch's save, that save sequence, or a
  > configuration export or import inspection is out waits instead of asking.

  Detail, proposed:

  > A close asked while a form's save, Test, Clear or editor Delete, a switch's save, that save sequence, or a
  > configuration export or import inspection is out waits instead of asking. A recipe's Delete is the exception: it
  > carries on by itself and holds no close (R-NR1D5).

- **R-NS0X3** (`CONTRACT/settings-and-preferences.md`), PR 3. Follows from the outcome. Its `enforced_by` gains
  `test:crates/gui/farhelm-gui/src/settings/recipe_leave_tests.rs::a_close_while_the_delete_is_out_closes_at_once`.

  Summary, current:

  > Closing Settings with unsaved changes asks once, naming the affected forms, with **Keep editing**, **Discard** and
  > **Save** (page shown in detail).

  Summary, proposed:

  > Closing Settings with unsaved changes asks once, naming the affected forms, with **Keep editing**, **Discard** and
  > **Save** (page shown, and the exception for a recipe being deleted, in detail).

  Detail, current:

  > When the affected forms are on one page, that page is shown behind the question; otherwise the shown page stays.

  Detail, proposed:

  > When the affected forms are on one page, that page is shown behind the question; otherwise the shown page stays.
  > Exception: while a recipe's Delete is out, the question leaves out that recipe's unsaved edits. If the Delete fails
  > after Settings has closed, they are gone. Accepted, because the user has just agreed to delete the whole recipe.

- **R-H6N07** (`CONTRACT/environments-recipes.md`), PR 3. Follows from the outcome. Its `enforced_by` gains the same
  test as R-NS0X3's. The start of the summary stays.

  Summary, second half, current:

  > and closing Settings includes the draft in the dialog's unsaved-changes question (a save in flight: R-DBKX9).

  Summary, second half, proposed:

  > and closing Settings includes the draft in the dialog's unsaved-changes question, except while the recipe's Delete
  > is out (R-NS0X3; a save in flight: R-DBKX9).

  Detail, current:

  > Closing Settings includes the recipe draft in the dialog's unsaved-changes question.

  Detail, proposed:

  > Closing Settings includes the recipe draft in the dialog's unsaved-changes question. While the recipe's Delete is
  > out, the draft is left out of that question and does not hold Settings open. If the Delete fails after Settings has
  > closed, the edits are gone. Accepted, because the user has just agreed to delete the whole recipe (R-NS0X3).

- **R-DK175** (`CONTRACT/keyboard-focus.md`), PR 5. Follows from the outcome; the exact words go to the maintainer. It
  lists an exception R-JV4T2 already makes.

  Summary, current:

  > (exceptions in detail: R-M8STH, R-W310D).

  Summary, proposed:

  > (exceptions in detail: R-JV4T2, R-M8STH, R-W310D).

  Detail, current:

  > Exceptions: Escape on a session-header confirmation returns focus to the terminal even when the header button held
  > focus (R-M8STH, R-RDWSH; Cancel still follows this rule), and Keep editing

  Detail, proposed:

  > Exceptions: closing Rename opened by its shortcut returns focus to the terminal even when another control held focus
  > (R-JV4T2), Escape on a session-header confirmation returns focus to the terminal even when the header button held
  > focus (R-M8STH, R-RDWSH; Cancel still follows this rule), and Keep editing

- **R-JV4T2** (`CONTRACT/desktop-chrome-and-ui.md`), PR 5. Follows from the outcome; the exact words go to the
  maintainer.

  Summary, current:

  > closing that dialog returns focus to the terminal. These key actions

  Summary, proposed:

  > closing that dialog returns focus to the terminal (an explicit exception to R-DK175). These key actions

  Detail, current:

  > These key actions apply only to presses and repeats that dictation has not consumed under R-6VHWT.

  Detail, proposed:

  > An explicit exception to R-DK175: closing Rename opened this way returns focus to the terminal even when another
  > control held focus before the shortcut. These key actions apply only to presses and repeats that dictation has not
  > consumed under R-6VHWT.

- **R-PQ8Y1** (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`), PR 5. Follows from the outcome. Only the test list
  changes; summary and detail stay. `review` stays because no test hovers an item outside the submenu's parent, and none
  has a submenu open beneath another layer.

  `enforced_by`, current:

  > test:crates/gui/farhelm-gui/src/layers/beside_tests.rs::submenu_help_leaves_the_parent_menu_clear, review

  `enforced_by`, proposed:

  > test:crates/gui/farhelm-gui/src/components/submenu.rs::a_menu_hover_does_not_replace_an_anchored_question,
  > test:crates/gui/farhelm-gui/src/session_list/menu_tests.rs::hovering_switches_submenus_and_preserves_the_expanded_parent_highlight,
  > review

- **R-B54V2** (`CONTRACT/feedback-announcements-help.md`), PR 5. Follows from the outcome. A label only; the
  maintainer-confirmed focus behavior stays.

  Summary, current:

  > Read Get started opens the guide and keeps Welcome open.

  Summary, proposed:

  > Get started guide opens the guide and keeps Welcome open.

  Detail, current:

  > **Read Get started** opens the first-session guide in the browser and leaves Welcome open.

  Detail, proposed:

  > **Get started guide** opens the first-session guide in the browser and leaves Welcome open.

- **R-RGF7Y** (`CONTRACT/session-view.md`), PR 5. Follows from the outcome. A label only. The detail stays.

  Summary, current:

  > **Read Get started** opens the first-session guide.

  Summary, proposed:

  > **Get started guide** opens the first-session guide.

- **R-VCW6N** (`crates/gui/farhelm-gui/src/desktop/INTERNALS.md`), PR 5. Follows from the outcome.
  `tests-installer-and-app` changes only this rule's test list.

  Summary, current:

  > An idle installed app's hover also explains that the readout turns red once a newer version is installed and then
  > offers the restart menu.

  Summary, proposed:

  > An idle installed app's hover also explains that the readout highlights when a newer version is ready, so the user
  > can restart to update.

- **R-MT5QX** (`crates/SHARED/agent-relay.md`), PR 6. Follows from the outcome. The summary stays.
  `restart-finds-the-conversation` rewrites the `--conversation` half of the same sentence; keep its words.

  Detail, current:

  > It holds template names to the bounds above, and a `--conversation` value to what

  Detail, proposed:

  > It holds a create to at most 64 template names, each at most 128 bytes and without control characters, and a
  > `--conversation` value to what

- **R-8K281** (`crates/SHARED/agent-relay.md`), PR 6. Follows from the outcome.

  Summary, current:

  > so a retry is free (cases and the mutating-verb exception in detail).

  Summary, proposed:

  > so a retry is free (cases, the mutating-verb exception and the accepted second opening of a link in detail).

  Detail, current:

  > For a mutating verb, a connection lost after the request was queued is `Timeout` instead (R-66SF7).

  Detail, proposed:

  > For a mutating verb, a connection lost after the request was queued is `Timeout` instead (R-66SF7). A link request
  > is non-mutating (R-RNE2D), so it is `Unavailable` even when the connection is lost after the page opened, and a
  > retry can open the page a second time. Accepted: a page opened twice loses nothing.

- **R-66SF7** (`crates/SHARED/agent-relay.md`), PR 6. Follows from the outcome.

  Summary, current:

  > is reported as `Timeout` with a look-before-retrying remedy; a listing keeps `Unavailable`.

  Summary, proposed:

  > is reported as `Timeout` with a look-before-retrying remedy; a non-mutating request (a listing, a link request, a
  > notify) keeps `Unavailable`.

  Detail, current:

  > A listing keeps `Unavailable`, having nothing to double-apply.

  Detail, proposed:

  > A listing keeps `Unavailable`, having nothing to double-apply. So do a notify, whose repeat only refreshes the same
  > mark (R-QDESX), and a link request (R-RNE2D), although its retry can open the page a second time, which is accepted
  > (R-8K281).

- **R-V4HZN** (`crates/SHARED/agent-relay.md`), PR 6. Follows from the outcome.

  Summary, current:

  > there is no supervisor-edge push channel apart from agent requests and the content-free change hint.

  Summary, proposed:

  > there is no supervisor-edge push channel apart from agent requests, tunnel acceptances and the content-free change
  > hint.

  Detail, current:

  > holds for everything except agent requests and the change hint (`SessionsChanged`, protocol 33), which carries no
  > session data.

  Detail, proposed:

  > holds for everything except agent requests, tunnel acceptances (`TcpTunnelAccepted`: only the helm can pick the
  > destination of a connection accepted on the host, R-37Z8X) and the change hint (`SessionsChanged`, protocol 33),
  > which carries no session data.

- **R-58387** (`crates/farhelm-helm/src/sessions/CONTRACT.md`), PR 6. Follows from the outcome. The second cited test,
  `a_create_reply_that_replays_the_source_id_is_refused_before_any_delete`, leaves this rule's `enforced_by`; R-FG7RX,
  which owns the veto, already cites it.

  Heading, current:

  > ### R-58387: Retries reconcile their original snapshot

  Heading, proposed:

  > ### R-58387: Managed-checkout retries reconcile their original snapshot

  Summary, current:

  > A create retried under a known intent key reconciles its original snapshot before reading current configuration or
  > compiling the launch; a replacement's identity also binds its source session and keeps its veto.

  Summary, proposed:

  > A managed-checkout create retried under a known intent key reconciles its original snapshot before reading current
  > configuration or compiling the launch, except that an agent's retry is checked first (detail); other keyed creates
  > are judged by what they resolve to now (R-WS66A).

  Detail, current:

  > a known key is looked up before anything that could have changed since the first attempt, so current settings can
  > neither refuse nor reshape a retry of an accepted create. A replacement's identity additionally names the session it
  > replaces, and its retry keeps the replacement's veto (R-FG7RX): a reply naming the source itself is refused before
  > anything is recorded.

  Detail, proposed:

  > a managed-checkout create's known key is looked up before anything that could have changed since the first attempt,
  > so current settings can neither refuse nor reshape a retry of an accepted create. An agent's retry is the exception:
  > its request must first still resolve (R-WAKXR) and today's launch pass the YOLO rule (R-ND66R), and an interrupted
  > attempt's original launch is checked again before it goes on (R-811C1). Any other keyed create compiles its launch
  > from what the request resolves to now before the supervisor sees the key, so its retry can be refused (R-9XRNS,
  > R-WS66A, R-WAKXR).

- **R-A6JEC** (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), PR 7. Follows from the outcome.
  `direct-approvals-show-the-action` and `direct-history-survives-restart` edit other sentences of this rule; one of
  them edits the first half of the detail sentence. Keep their words. The permission mode is left out on purpose: a
  Guarded launch that cannot be guarded fails (R-3CZP5).

  Summary, current:

  > Apply mode, model and effort before the first turn and after `/clear`.

  Summary, proposed:

  > Apply mode, model and effort before the first turn and after `/clear` (a model or effort the agent does not offer is
  > a warning: R-ZE9PQ).

  Detail, current:

  > one not offered then is a warning, leaving the agent's own.

  Detail, proposed:

  > a model or effort not offered when its turn comes is a warning, leaving the agent's own.

- **R-5JY58** (`CONTRACT/harness-grok.md`), PR 7. Follows from the outcome.

  Summary, current:

  > with one notification per launch (known gaps in detail).

  Summary, proposed:

  > with one notification per launch (unproven for Grok Build 2.x; this and the known gaps in detail).

  Detail, current:

  > Known gaps: a nested process can report first if the parent has not yet reported, and a conversation stored before
  > the upgrade that introduced the pin can have no pin.

  Detail, proposed:

  > Known gaps: a nested process can report first if the parent has not yet reported, and a conversation stored before
  > the upgrade that introduced the pin can have no pin. The tests of the correction cover only the old Grok. For Grok
  > Build 2.x it is unproven: it needs the outer Grok's backend among the nested reporter's recorded ancestors, and
  > nobody has recorded a real process tree that shows whether it is there.

- **R-HR1TV** (`crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md`), PR 7. Follows from the outcome.
  The summary stays.

  Detail, current:

  > A launch never reached a host when it is unconfirmed with no launch record.

  Detail, proposed:

  > A launch never reached a host when it is unconfirmed with no launch record. When no live host carries the row's tag
  > and the file of the socket it names is missing, the host is absent without a search for its process: only removal
  > from outside takes a live host's file away, which is outside every guarantee (R-EQ4P1). R-HQRVS's process search
  > belongs to connecting to a socket and to removing a gone one's file (R-T7MEZ).

- **R-HQRVS** (`crates/farhelm-supervisor/src/hosts/CONTRACT.md`), PR 7. Follows from the outcome. The "Why" paragraph
  stays.

  Heading, current:

  > ### R-HQRVS: Never gone while a process serves the socket

  Heading, proposed:

  > ### R-HQRVS: Connecting never judges a served socket gone

  Summary, current:

  > A socket is never judged gone, and an unavailable host never lacks a pid, while a live same-user process's command
  > line ends with

  Summary, proposed:

  > Connecting to a socket never judges it gone, nor reports an unavailable host without a pid, while a live same-user
  > process's command line ends with

  Detail, current:

  > A socket is never judged gone, and an unavailable host never lacks a pid, while the process table shows a live
  > process of the same user whose command line ends with `--socket <an absolute path with that socket's file name>`
  > (rows the walk cannot read, and command lines that cannot be read, are passed over).

  Detail, proposed:

  > Connecting to a socket never judges it gone, nor reports an unavailable host without a pid, while the process table
  > shows a live process of the same user whose command line ends with
  > `--socket <an absolute path with that socket's file name>` (rows the walk cannot read, and command lines that cannot
  > be read, are passed over). This covers only what connecting decides; removing a gone socket's file searches again
  > (R-T7MEZ). A starting supervisor that finds no live host carrying a main terminal's tag, and finds the socket file
  > its row names missing, takes the host as absent without this search
  > (`crates/farhelm-supervisor/src/service/core/host_handover/INTERNALS.md`, R-HR1TV).

- **R-2YXHK** (`crates/farhelm-terminal-emulator/INTERNALS.md`), PR 7. Follows from the outcome.

  Summary, current:

  > Snapshot fixups must hold only cells live output can make.

  Summary, proposed:

  > The version 1 snapshot reader checks each value of a fixup against version 1's fixed limits, not whether live output
  > could make the cell.

  Heading, and a new detail text, current:

  > ### R-2YXHK: Fixups hold only live-made cells

  Heading, and a new detail text, proposed:

  > ### R-2YXHK: What the version 1 reader refuses in a fixup
  >
  > The limits are in `src/snapshot/v1/mod.rs`, "Reading". The reader does not check whether live output could store the
  > characters it reads or combine the flags. A corrupt or forged blob with such a cell is therefore restored instead of
  > costing R-4QTDA's typed error, and the emulator must survive it. Farhelm writes no such cell, and version 1's
  > reading rules are frozen (R-N3SAM).

- **`crates/terminal-host/SPEC.md`, "The command line" text**, PR 8. Follows from the outcome. Not a numbered rule. The
  words are the agent host's (R-B3W16).

  Text, current:

  > its length field may be up to `MAX_SPEC`, so the host reads at most `MAX_SPEC` + 4 bytes from stdin.

  Text, proposed:

  > its length field may be up to `MAX_SPEC`, so the host reads at most `MAX_SPEC` + 5 bytes from stdin: the four of the
  > length field, the frame, and one byte more that tells a spec past the limit from one exactly at it.

- **R-53Q3V** (`crates/gui/farhelm-gui/src/prompt/CONTRACT.md`), PR 9. Follows from the outcome; the exact words go to
  the maintainer. It repeats the condition R-VMEW7 already sets.

  Summary, current:

  > The refusal leaves focus where it is, even on the re-armed answer where a fresh Enter retries.

  Summary, proposed:

  > The refusal leaves focus where it is, even on the re-armed answer, where a fresh Enter retries once the refusal is
  > on screen (R-VMEW7).

  Detail, current:

  > A fresh Enter there retries the action (including a deletion) even if the intervening press tried to dismiss the
  > question.

  Detail, proposed:

  > Once the refusal is on screen (R-VMEW7), a fresh Enter there retries the action (including a deletion) even if the
  > intervening press tried to dismiss the question.

- **R-YRX91** (`crates/farhelm-proto/CONTRACT.md`), PR 10. Follows from the outcome; the exact words go to the
  maintainer. A credential rule. The summary, which points to the detail for the bounds, stays.

  Detail, current:

  > The agent-credentials bound equals the supervisor reader's own cap

  Detail, proposed:

  > Agent-credentials content is at most 1 MiB and a GitHub token at most 4096 bytes. The agent-credentials bound equals
  > the supervisor reader's own cap

- **R-N40W8** (`CONTRACT/direct-agents.md`), PR 11. An approval rule: the maintainer chose this behavior and approved
  this text on 2026-12-24. Only the first clause of the summary and the first paragraph of the detail change.

  Summary, current:

  > A pending permission request pins above the editor showing the exact untruncated action and options;

  Summary, proposed:

  > A pending permission request pins above the editor showing the exact untruncated action and options (details the
  > agent puts only in its private fields are not shown; accepted, detail);

  Detail, current:

  > The ask bar shows the exact command, path or diff the agent asks about, untruncated, and the choice acts on the
  > option the bar showed, never on a position the agent may since have reordered.

  Detail, proposed:

  > The ask bar shows the exact command, path or diff the agent asks about, untruncated, and the choice acts on the
  > option the bar showed, never on a position the agent may since have reordered. Accepted gap: a detail the agent puts
  > only in its private protocol fields (`rawInput` or `_meta`), and not in the title, paths or content, is not shown,
  > and nothing on the bar says so (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, R-2G0T3).

- **R-47Y29** (`CONTRACT/open-url-and-tunnels.md`), PR 12. Follows from the outcome; the exact words go to the
  maintainer. The maintainer confirmed this rule on 2026-12-12 and 2026-12-22 and accepted the gap on 2026-12-24. The
  rest of the summary and the other paragraphs stay.

  Summary, current:

  > and Cmd-click on a loopback link that cannot be tunneled is refused with an explanation rather than opening on this
  > Mac.

  Summary, proposed:

  > and Cmd-click on a loopback link that cannot be tunneled is refused with an explanation rather than opening on this
  > Mac. Off a Mac, a remote session's loopback link opens on the user's own computer without a warning (accepted gap,
  > detail).

  Detail, current:

  > Cmd-click on such a link is then refused with an explanation: it opens nothing on this Mac and sends the helm
  > nothing.

  Detail, proposed:

  > Cmd-click on such a link is then refused with an explanation: it opens nothing on this Mac and sends the helm
  > nothing.
  >
  > Accepted gap: the Linux desktop app has none of this protection. A click on a loopback link of a remote session
  > opens that address on the user's own computer, the wrong machine, and nothing says so. It is accepted until tunnels
  > from remote sessions come to Linux (`TODO.md`, "Linux support"), because on Linux the app has no installer and is
  > run from a build (R-8QWNH).

- **R-6KVKF** (`CONTRACT/terminal-links.md`), PR 13. Follows from the outcome; the exact words go to the maintainer. The
  maintainer confirmed this rule on 2026-12-19 and decided "Go with the council." on 2026-12-24. The named misses after
  "unlinked text" and the closing sentence stay.

  Summary, current:

  > The warning is an aid, not a guarantee: a listed set of disguises go unwarned, and the always-shown real host is
  > what remains (accepted; list in detail).

  Summary, proposed:

  > The warning is an aid, not a guarantee: it catches common disguises only and will sometimes miss one or warn about
  > an honest link, and reports of further ones aren't wanted, because the always-shown real host is what counts
  > (accepted; known misses in detail).

  Detail, current:

  > Accepted: unlinked text around the hyperlink is outside the comparison;

  Detail, proposed:

  > Accepted, and not a complete list: unlinked text around the hyperlink is outside the comparison;

- **R-1P2ZG** (`crates/farhelm-supervisor/src/service/sweep/CONTRACT.md`), PR 14. Follows from the outcome; the exact
  words go to the maintainer. A rule about consent to delete. The summary stays. `deletes-finish-or-say-why` and
  `agents-start-behind-wrappers` add text elsewhere in this rule; keep it.

  Detail, last sentence, current:

  > A session in a sandbox or container is deleted with consent to stop its agent unless its row shows Error (R-KDK57),
  > and one showing Error can still be removed with its environment (R-9953G, R-0RC7R).

  Detail, last sentence, proposed:

  > A session in a sandbox or container is deleted with consent to stop its agent unless its row shows a directly
  > integrated agent's Error whose agent is not shown as ended (R-KDK57), and one showing Error can still be removed
  > with its environment (R-9953G, R-0RC7R).

- **R-QKS1Y** (`CONTRACT/feedback-announcements-help.md`), PR 5, removed: its summary line, heading and detail. Follows
  from the outcome ("Remove R-QKS1Y, or reword it to what R-6MZVY says"). R-6MZVY stays as it is and is then the only
  rule.

  Summary, current:

  > A ready announcement batch behind another modal waits for that modal to close.

- **Manifests** of `settings/`, `settings/ntfy/`, `settings/credentials/` and `settings/recipes/`, PR 4. Follows from
  the outcome. The entries are under "Implementation outline". They change what reviews read, not a rule.

### Concerns

- R-3BX7G, supervisor wire: no. PRs 6 and 10 edit rule text and a comment in the protocol crate; no message, limit or
  meaning changes.
- R-6D400, terminal and agent host wire: no. PR 8 corrects a document and a comment; no byte or limit changes.
- R-RDJKN, release site and web: no. Only pins of existing rules are added.
- R-ZM4W8, persisted state: no. R-2YXHK describes the reader that exists.
- R-QMPWJ, running sessions: no. No running host behaves differently or is asked for anything new.
- R-C5698, installer and updater layout: no. The version hover's words are described as they are.
- Does an older or newer component see something else? No. No message, stored value or limit changes.
- Does something else survive a restart, or does a running session need something after an update? No.
- The installer's or updater's layout, the Mac bundle or the release site? No.
- The CLI agents are taught, or what an agent sees in its terminal? No. PR 6 describes what a link request answers
  today.
- An outbound connection, credential flow, trust decision or destructive action? Behavior, no. The texts of rules about
  them, yes: PRs 9 to 14. Each is brought in line with what the app does and gives nothing up that it enforces. PRs 11
  and 12 write down gaps the maintainer accepted.
- A branch per agent or provider? No code changes. R-5JY58 is Grok's own rule.

## Release note

No release note needed.
