# Write down six accepted cases

NOTE: This is a plan for an unattended run, not a spec. The module spec tree wins over it, except where this file
carries a rule edit as an explicit step.

You are the executing agent. This file is your goal, and you have no other context from its planning. It schedules
triage outcomes recorded in `TRIAGE_OUTCOMES.md`, which the maintainer decided on 2026-12-24.

## Where to run, and how to resume

This goal runs inside a checkout of the GitHub repository `scode/farhelm`: the nearest Git worktree or jj workspace
containing your working directory. Confirm first that one of that checkout's remotes points at the repository (SSH and
HTTPS URLs both match). If none does, stop, write nothing, and say that the goal has to be started from a checkout of
the project. Project paths in this file are relative to the checkout's root.

Then follow `plans/.agents/executing.md`, "Executing one plan". The working log is `log.md` in the directory that
`cargo xtask records path plan/accept-six-edge-cases` prints, once you hold the plan's claim. Invoke the
`agent-resumeable` skill with that file's path. If the log exists, read it and resume where it left off, checking it
against the version control state and the open `plan/accept-six-edge-cases/` pull requests. If it does not exist, this
is a fresh start.

Before the first change, read what the "Executing triage outcomes" section of `review_feedback_queue/AGENTS.md` lists.
For each finding, read its ledger entry and its feedback file. The code has moved since the triage: confirm each problem
still exists before fixing it, and put a problem that is already gone in the report instead of inventing work.

## How to work

- The maintainer requires that no part of your own work goes to a weaker model or a lower effort than your own. Do not
  invoke, load or follow `scode-galaxy-brain` or `scode-model-routing`. If galaxy-brain is already active, stop it: this
  file is the maintainer's instruction to do so. Sub-agents at your own model and effort are fine, and worth considering
  where they finish the work sooner at the same quality. Agents that could conflict can work in separate worktrees or jj
  workspaces, and you merge the results. You own the stack and every pull request. Launch a model you cannot reach
  natively through `scode-harness-shellout`.
- The reviews this file and the plans flow require are not delegation of your work and are exempt from that rule: the
  review gate, the scope reassessment (at your own model and effort), and the sub-agents `plans/AGENTS.md`, "Sub-agents
  this file requires", lists, the spec-compliance review among them.
- Build a linear stack with the `jjstack` skill, on `main@origin` or on this plan's own open pull requests when
  resuming, never on another plan's. One draft pull request per triage outcome, as
  `review_feedback_queue/.agents/execute-outcomes.md`, "Execute triage outcomes", requires, with the bookmarks given
  under "Pull requests". When a pull request turns out wrong, restructure it instead of stacking a correction on top.
  Never mark one ready, and never merge.
- Never edit anything under `plans/`. The plan's state moves only through the queue script.
- Log design decisions that could have gone another way in the working log as they happen, labelled DECISION.

### Resource watchdog

Right after the resume protocol and before any delegation, start the watchdog that ships with the `scode-build-goal`
skill: `scripts/watchdog` next to that skill's `SKILL.md`, with symlinks resolved. Follow the skill's "Resource
watchdog" item for arming, proving, acting on and stopping it. Write no watchdog of your own.

- Status file: `farhelm-plan-accept-six-edge-cases-watchdog.json` in the parent directory of the executing checkout
  (`plans/.agents/outside-files.md`, "Files outside the repository").
- Watched paths: the checkout's root, the home directory, `/tmp`, the status file's directory, your scratch directory,
  and any build directory you later create on another filesystem. Interval 60 seconds, default alert levels.
- Run `watchdog check` before every launch of a delegate or a large build, and at natural boundaries. A shortage means:
  stop launching, free what this run owns, and resume once the check passes.

### Scope reassessment

Before you build something substantially different from the outline below (a new subsystem, persistent state or a
compatibility layer it does not name, or a second copy of an existing mechanism), have a fresh-context sub-agent review
the departure. Give it this file, the outcomes, the current diff, what you want to change and why, and the simpler
alternative you ruled out, with this charter:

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

Do the same when a component keeps needing corrections after repeated reviews, before another round of repairs.

### Review gate

Before you finish a pull request, one fresh-context agent reviews its changes. The maintainer requires Opus at high
effort for it. Give the reviewer the checkout's root, the commit range, the file its findings go to, this file's goal
and acceptance criteria, and this charter in full. When tests or fixtures changed, include the whole text of
`.agents/test-authoring.md`.

> Review the changes of one pull request in the range you are given. Look for general correctness (bugs, unhandled
> cases, broken invariants, behavior that departs from the goal's acceptance criteria), design (whether the shape of the
> change fits the codebase and the goal, and whether a simpler shape would do) and idiomatic code for the languages
> involved. For changed tests, also apply the checklist included in this prompt. Report findings to the named file, most
> severe first, each with the file, the quoted code, what is wrong and the smallest fix. Say so when you find nothing.
> Edit nothing and touch no version control state.

Address the findings before moving on. Then run the spec-compliance review on every pull request that needs one, as
`plans/.agents/executing.md`, "Executing one plan", steps 8 and 11, describe.

### When something is unclear

Nobody is watching this run. Never ask the maintainer anything in conversation: no question tool, no approval prompt, no
offer of more work, no turn that ends waiting for a reply. Decide a fork that stays within the agreed scope yourself and
log it. If a decision only the maintainer can make is missing (a real change of scope, a weakened guarantee, dropped
behavior, or a rule change that needs them and that this file does not list), finish what does not depend on it, then
block as `plans/.agents/executing.md`, "Executing one plan", step 10, describes. Things worth knowing and possible
follow-ups go in the report as statements.

## Goal

The maintainer looked at six rare cases where Farhelm does something a user might not expect, and accepted them as they
are. Nothing changes for users. Farhelm's rules should say that each case is accepted and why, so that later reviews
don't report it again and nobody "fixes" it by accident:

- A Delete still waiting its turn on a host runs even if another Farhelm takes the host over meanwhile
  (`waiting-delete-runs-after-takeover.md`).
- Allowing an agent's request to stop a session also stops a program that was started there while the request waited
  (`agent-stop-approval-ends-newer-run.md`).
- Stop, Delete or Replace of a session that shows open terminal tabs also closes one opened so recently that the session
  list doesn't show it yet (`just-opened-tab-closed-uncounted.md`).
- Uninstalling from a Mac deletes the files of a disk mounted inside Farhelm's own folder if the disk's name is
  ambiguous (`mac-uninstall-deletes-oddly-named-mount.md`).
- After picking the agent's own `/clear` in the chat view's menu, pressing Ctrl+C and bringing the line back, Enter runs
  Farhelm's `/clear` (`recalled-agent-clear-runs-farhelm-clear.md`).
- Ctrl+C pressed just as the agent finishes can stop the next waiting message's work
  (`ctrl-c-interrupts-next-queued-turn.md`).

## Acceptance criteria

- For each of the six findings, the rule named under "Pull requests" says that the behavior is accepted, and gives the
  reason. This is the outcome's own criterion: "The rule says this behavior is accepted, and why. No code change."
- Each text is true of the code at the time its PR is written.
- No file outside the rules, their history, the triage ledger and the review feedback queue changes.
- The maintainer's confirmation is on record, dated, for every edited rule.

## Settled decisions

### The maintainer's

- One question settled these: "Are these seven acceptable as they are, and should Farhelm's rules say so?" The answer on
  2026-12-24 was "Accept six, fix the outdated approval": "Six stay as they are, with the reason written into the
  rules." The seventh finding is in another plan.
- "No code change" is part of each outcome.

### Binding repository constraints

- A rule is maintainer-confirmed when a history entry that cites it records the confirmation (`INTERNALS.md`, R-SMCM7).
- Rules, summaries and details agree with each other and with the code (`.agents/spec-compliance-review.md`, "Checks
  beyond the verdicts").

### The planner's

- **Each text goes where the rule already describes the behavior.** Four of the six rules describe the case without
  saying that it is accepted. A new list of accepted cases would be a second place to keep in step.
- **The reasons are the ones the maintainer was shown with the question.** They are written out under "Pull requests".
  PR 4 adds one that the change which introduced the behavior recorded. Improve the wording if needed, but don't add
  reasons.
- **The type is `docs`, with no changelog fragment.** Nothing a user can see changes.
- **No tests are added.** The outcomes say that no code changes, and a test would pin behavior that is only tolerated.
- **Fallback if the code has moved on.** If a landed change already removed one of the cases, don't write a rule
  accepting it. Record the outcome as overtaken, naming the change, and remove its queue item. If the case still exists
  but works differently in a detail, describe what the code does, as long as the accepted outcome for the user is the
  same or milder.

## Implementation outline

Each PR edits one rule, adds one history entry and does its triage bookkeeping. PR 3 also names its rule in R-MSEN9, and
PR 5 also edits R-QHC43. The texts are below. The code to check each one against:

1. `handle_delete_session` in `crates/farhelm-supervisor/src/service/handlers.rs`: the Delete runs on its own task,
   which waits for its turn and never asks again who owns the host.
2. The Stop arm in `crates/farhelm-helm/src/agent_requests.rs`: it sends a Stop without guards once the card is allowed.
   The card's facts come from `session_facts` in `crates/gui/farhelm-gui/src/approvals/model.rs` and name no run or
   status.
3. `DeleteGuard::for_session` in `crates/farhelm-proto/src/lib.rs` and `guard` in
   `crates/gui/farhelm-gui/src/session_list/stop.rs`: the host is asked to refuse open tabs only when the list showed
   none. `crates/gui/farhelm-gui/src/terminal/set.rs` makes its tabs from the same list.
4. `MAC_MOUNT_POINTS_SH` in `crates/farhelm-helm/src/provisioning/macos.rs` and `remove_directory` in `backend.rs`
   beside it.
5. `HistoryExit::apply` in `crates/gui/farhelm-gui/src/direct_agent/view.rs`: Ctrl+C keeps a command name Farhelm wrote,
   and drops the menu's pick. The test `a_typed_clear_cleared_and_recalled_still_runs_farhelms_clear` pins the
   neighboring case.
6. `interrupt` and `cancel_turn` in the same file.

New persistent state: none. Out of scope: any code, test or comment; the seventh finding; docs pages.

Size: a few lines in one rule for each PR, and in a second one for PRs 3 and 5.

## Pull requests

The PRs don't depend on each other.

1. **`plan/accept-six-edge-cases/01-delete-after-takeover`**, `docs(spec): accept a waiting delete after a take-over`
   - Finding: `waiting-delete-runs-after-takeover.md`. Rule: R-S6GA7 in `INTERNALS.md`.
   - Text, after the "Limits" paragraph: "Accepted: a supervisor Delete that was accepted and is still waiting for its
     turn when another Farhelm takes the host over runs under the new owner, who isn't told. The user asked for exactly
     that Delete."
2. **`plan/accept-six-edge-cases/02-agent-stop-newer-run`**, `docs(spec): accept an agent stop ending a newer run`
   - Finding: `agent-stop-approval-ends-newer-run.md`. Rule: R-1K60C in `CONTRACT/agent-cli-core.md`, summary and
     detail.
   - Text: "Accepted: the approval covers whatever runs in the session when the user allows it. If the session was
     restarted while the card waited, its new main program is stopped. The card names the session and says that its main
     program (named as in R-C5WEG) and all its terminal tabs are stopped. It shows no status and no particular run, and
     that is what happens."
3. **`plan/accept-six-edge-cases/03-just-opened-tab`**, `docs(spec): accept closing a tab the list does not show yet`
   - Finding: `just-opened-tab-closed-uncounted.md`. Rule: R-7KJS4 in `CONTRACT/destructive-consent.md`, heading,
     summary and detail, and R-MSEN9 there, which lists it as an exception.
   - Text: "The same is accepted for a tab opened just before, when the session list doesn't show it yet but shows
     another tab: the question doesn't count it, and it is closed too, also when Skip session confirmations (R-CR7XB)
     skipped the question. The app shows a tab only once the list holds it, so nothing can have been typed in one that
     isn't listed."
4. **`plan/accept-six-edge-cases/04-mac-ambiguous-mount`**, `docs(spec): accept losing an oddly named mac mount`
   - Finding: `mac-uninstall-deletes-oddly-named-mount.md`. Rule: R-KKKEH in
     `crates/farhelm-helm/src/provisioning/CONTRACT.md`, summary and detail.
   - Text, after "A nested mount with an ambiguous name can therefore go undetected": "Its files are then deleted with
     the folder. Accepted: this needs a disk mounted inside Farhelm's own folder whose line in the mount list holds a
     second " on " or " (", which practically never happens, and the maintainer chose to leave such names alone.
     Refusing on every such line had let unrelated volumes block uninstall."
5. **`plan/accept-six-edge-cases/05-recalled-clear`**, `docs(spec): accept that a recalled clear is farhelm's`
   - Finding: `recalled-agent-clear-runs-farhelm-clear.md`. Rule: R-51AQN in
     `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, detail, and R-QHC43 in `CONTRACT/direct-agents.md`, detail,
     which it refines.
   - Text, after the sentence that ends "unless Farhelm wrote its name (Tab, a history walk or a put-back)": "A typed
     `/clear` recalled this way runs Farhelm's `/clear` even if the user had moved the highlight to the agent's own
     `/clear` before Ctrl+C: clearing the draft gives up the menu's pick, as Escape does. Accepted, although Farhelm's
     `/clear` also discards prompts waiting at the host: the editor reads `/clear`, and that command runs." In the same
     rule, "only explicit Escape dismisses the pick" becomes "only explicit Escape, or clearing the draft with Ctrl+C,
     dismisses the pick". R-QHC43 gets one sentence that says the same, given under "Must change".
6. **`plan/accept-six-edge-cases/06-interrupt-next-turn`**, `docs(spec): accept a late interrupt hitting the next turn`
   - Finding: `ctrl-c-interrupts-next-queued-turn.md`. Rule: R-HCKBW in
     `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, detail.
   - Text, after "which may be a newer one than the viewer has seen": "So a Ctrl+C pressed just as a turn ends can stop
     the turn of the next waiting prompt, and with it any commands the agent had carried into that turn. Accepted as
     sub-second early input (`CONTRACT/helm-connection.md`, R-5NHH8): the stopped prompt stays in the conversation, and
     Up brings its text back."

Every PR also adds one dated history entry citing its rule (PRs 3 and 5: both rules): the maintainer accepted the
behavior on 2026-12-24, with the triage outcome as source. PRs 1 to 3 add it to `spec-lore/HISTORY.md`. PR 4 adds it to
`spec-lore/crates/farhelm-helm/src/provisioning/HISTORY.md`, PR 5 to
`spec-lore/crates/gui/farhelm-gui/src/direct_agent/HISTORY.md`, and PR 6 to
`spec-lore/crates/farhelm-supervisor/src/direct_agent/HISTORY.md`. PR 5 adds an entry citing R-QHC43 to
`spec-lore/HISTORY.md` too. Its R-51AQN entry says that it adds Ctrl+C to the 2026-12-22 choice that only Escape or an
edit gives the pick up. The proof for each PR is the comparison of its text with the code named above, and
`python3 -B scripts/spec-for check`.

## Done

Every pull request listed above exists as an open draft, holds its ledger and queue bookkeeping, and has passed its
review gate, and the latest `## Decisions` entry in this file, if there is one, is satisfied. Delivering the report is
your closing step, not part of the goal. Merging is not your job.

## Spec compliance

The planning review checked this plan against the module spec tree. `plans/.agents/executing.md`, "Executing one plan",
steps 8 and 11, run the review again on the built work, and `.agents/spec-compliance-review.md`, "Repeating a review",
says when a pass has to be repeated. Each rule edit below belongs in the pull request named with it. A rule change that
needs the maintainer and is not listed here is a block. Verified local text and spec corrections do not restart ordinary
code review, scope reassessment or unaffected runtime checks.

### Must honor

- R-SMCM7 (`INTERNALS.md`): a confirmation counts once a dated history entry records it.
- R-4DGJ9 (`INTERNALS.md`): rules that repeat a changed decision are reconciled, here R-MSEN9 with R-7KJS4, and R-QHC43
  with R-51AQN.
- R-9BG71 (`CONTRACT/destructive-consent.md`): a session that showed no tabs still refuses when one is open.
- R-CR7XB (`CONTRACT/destructive-consent.md`), R-PAD9D (`CONTRACT/sessions-delete.md`): which questions the switch
  skips, whatever that list is when the PR is written.
- R-C5WEG (`CONTRACT/agent-cli-core.md`), R-YART0 (`crates/farhelm-helm/src/approvals/CONTRACT.md`): what a Stop card
  calls the program; a Stop is refused if the host's connection changed while the card waited.
- R-5NHH8 (`CONTRACT/helm-connection.md`): the accepted sub-second window that R-HCKBW's new text cites.
- R-T95MM (`CONTRACT/hosts-connection.md`), R-FCR49 (`crates/farhelm-supervisor/src/service/INTERNALS.md`): take-over;
  both silent on waiting work, unchanged.
- R-F8PMQ (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), R-P8XKC (`CONTRACT.md` beside it): a cleared draft
  is kept without the menu's pick; the protection against running Farhelm's `/clear` is for a pick lost by a closure,
  not by Ctrl+C.
- R-DBDAA (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`), R-7SXR6 (`CONTRACT/harness-antigravity.md`): what an
  interrupt acts on, and that it ends carried commands.

### Must change

All are confirmed by the maintainer: each triage outcome of 2026-12-24 names its rule and says that the rule records the
behavior as accepted, with the reason. R-MSEN9 and R-QHC43 only follow the cases accepted in R-7KJS4 and R-51AQN. No
behavior changes. Several of these rules govern destructive actions or consent, which is why the confirmation matters.

- **R-S6GA7**, `INTERNALS.md`, PR 1.
  - Current text: "Limits: the rule does not ask for work to outlive the process doing it; … Nor does it forbid
    deliberate cancellation: an explicit cancel, such as a Delete interrupting an upload, is part of the action's own
    logic, not a side effect of a connection closing."
  - Added after it: "Accepted: a supervisor Delete that was accepted and is still waiting for its turn when another
    Farhelm takes the host over runs under the new owner, who isn't told. The user asked for exactly that Delete."
- **R-1K60C**, `CONTRACT/agent-cli-core.md`, PR 2.
  - Current summary: "An approved agent stop stops the session's main program and closes all its terminal tabs; the
    card's Stop heading names both."
  - New summary: the same, plus "It covers whichever run is current when the user allows it (accepted)."
  - Current detail: "The verb is `farhelm agent stop --session <id>`."
  - Added detail: "Accepted: the approval covers whatever runs in the session when the user allows it. If the session
    was restarted while the card waited, its new main program is stopped. The card names the session and says that its
    main program (named as in R-C5WEG) and all its terminal tabs are stopped. It shows no status and no particular run,
    and that is what happens."
- **R-7KJS4**, `CONTRACT/destructive-consent.md`, PR 3.
  - Heading: "Tabs opened after a tab-naming prompt" becomes "Tabs opened too late to be counted".
  - Current summary: "A terminal tab opened between a prompt that named open tabs and the click is closed with the
    others; the prompt need not name the exact tabs (accepted)."
  - New summary: "Where open tabs were shown, a terminal tab opened between the prompt and the click, or too recently
    for the session list to show it, is closed with the others; the prompt need not name the exact tabs (accepted)."
  - Current detail: "Accepted gap: a tab opened after such a prompt was shown is closed without its own consent."
  - Added detail: "The same is accepted for a tab opened just before, when the session list doesn't show it yet but
    shows another tab: the question doesn't count it, and it is closed too, also when Skip session confirmations
    (R-CR7XB) skipped the question. The app shows a tab only once the list holds it, so nothing can have been typed in
    one that isn't listed."
- **R-MSEN9**, `CONTRACT/destructive-consent.md`, PR 3. No new exception, only a pointer to R-7KJS4's.
  - Summary: "(exceptions: R-A4QZ1, R-M5PQW, …" becomes "(exceptions: R-7KJS4, R-A4QZ1, R-M5PQW, …".
  - Detail: "The exceptions are leftover background jobs after the main program exited (R-A4QZ1), …" becomes "The
    exceptions are a terminal tab opened too late to be counted where others were shown (R-7KJS4), leftover background
    jobs after the main program exited (R-A4QZ1), …"
- **R-KKKEH**, `crates/farhelm-helm/src/provisioning/CONTRACT.md`, PR 4.
  - Current summary, end: "Ambiguous, malformed and non-absolute lines stay ignored, so a nested mount can go
    undetected."
  - New summary, end: "Ambiguous, malformed and non-absolute lines stay ignored, so a nested mount can go undetected and
    its files be deleted (accepted)."
  - Current detail, end: "A nested mount with an ambiguous name can therefore go undetected."
  - Added detail: "Its files are then deleted with the folder. Accepted: this needs a disk mounted inside Farhelm's own
    folder whose line in the mount list holds a second " on " or " (", which practically never happens, and the
    maintainer chose to leave such names alone. Refusing on every such line had let unrelated volumes block uninstall."
- **R-51AQN**, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`, PR 5.
  - Current detail, in part: "A draft kept in the prompt history (cleared with Ctrl+C or saved on leaving a history
    walk, R-F8PMQ) was never submitted and comes back as the text it was, so a `/clear` the user typed still runs
    Farhelm's `/clear`, unless Farhelm wrote its name (Tab, a history walk or a put-back)."
  - Added after it: "A typed `/clear` recalled this way runs Farhelm's `/clear` even if the user had moved the highlight
    to the agent's own `/clear` before Ctrl+C: clearing the draft gives up the menu's pick, as Escape does. Accepted,
    although Farhelm's `/clear` also discards prompts waiting at the host: the editor reads `/clear`, and that command
    runs."
  - Current detail, earlier: "only explicit Escape dismisses the pick". New: "only explicit Escape, or clearing the
    draft with Ctrl+C, dismisses the pick".
- **R-QHC43**, `CONTRACT/direct-agents.md`, PR 5. Reconciled with R-51AQN (R-4DGJ9); the same outcome covers it. The
  summary stays.
  - Current detail, in part: "explicitly picking, Tab-completing, or recalling the agent's command keeps it as an agent
    prompt."
  - Added after it: "Clearing the draft with Ctrl+C gives up a highlighted row: a typed `/clear` brought back with Up
    runs Farhelm's (accepted, R-51AQN in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`)."
- **R-HCKBW**, `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`, PR 6.
  - Current detail, in part: "A cancel names no turn. The runtime applies it to whichever turn is open when it handles
    the input, which may be a newer one than the viewer has seen."
  - Added after it: "So a Ctrl+C pressed just as a turn ends can stop the turn of the next waiting prompt, and with it
    any commands the agent had carried into that turn. Accepted as sub-second early input
    (`CONTRACT/helm-connection.md`, R-5NHH8): the stopped prompt stays in the conversation, and Up brings its text
    back."

### Concern answers

- R-3BX7G (wire): no, rules only.
- R-6D400 (running hosts, snapshots): no.
- R-RDJKN (release site, feedback): no.
- R-ZM4W8 (persistence): no.
- R-QMPWJ (running sessions): no.
- R-C5698 (installer, updater, uninstall): no. R-KKKEH's text about uninstall changes, not what uninstall does.
- What an older or newer component sees: no.
- What survives a restart: no.
- Installer, updater, Mac bundle or release site layout: no.
- Command line surface or what an agent sees: no.
- Outbound connection, credential flow, trust decision, destructive action: no change in behavior. Five of the six texts
  describe what a destructive action covers; the contracts are the edited rules themselves.
- Per-harness or per-provider branch: no.

### Routing

```
scripts/spec-for INTERNALS.md crates/farhelm-helm/src/provisioning/macos.rs \
  crates/gui/farhelm-gui/src/direct_agent/view.rs crates/farhelm-supervisor/src/direct_agent/runtime.rs
scripts/spec-for --part agent-cli-core
scripts/spec-for --part destructive-consent
```

## Release note

No release note needed.
