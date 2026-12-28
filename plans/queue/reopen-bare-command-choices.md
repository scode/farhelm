# Let Enter reopen /model and /effort after Escape

## Settled request

- **Let Enter reopen /model and /effort after Escape.** Accept either bare command with trailing spaces too. Explain
  missing choices, a waiting form or insufficient space. Keep Escape suppression for incomplete commands and recalled
  text. From plan `slash-menu-keeps-the-pick`.

## Implementation and acceptance

Start with `crates/gui/farhelm-gui/src/direct_agent/view.rs` and `slash.rs`. Keep the dock, composition, fresh-key,
presentation and offered-row checks first. Enter on a shown choice still runs that choice. For a closed menu use the
existing draft kind and typed parser. Let a complete setting command's `Run::Fill` request choices independently of the
fragment reopen flag. Keep incomplete names and values subject to Escape. Never trim a leading space or multiline
message into a command. Preserve picked identities, including colliding agent names, and literal recalled, returned and
dictated messages.

Reuse the existing fill, gesture mark, anchor and refusal line. Check a waiting form, absent option, empty choices and
lack of room before touching the draft. Keep chips, text and focus on refusal. A fresh Enter after the obstacle goes
away should work and clear stale feedback. Restoration and late arrivals alone never reopen. Keep history walks
suppressed. Leave bare slash, clear and host-side setting behavior alone.

In `tests/draft_kind.rs` and `tests/slash_menu.rs`, drive both commands with zero and several trailing spaces through
Escape and a fresh Enter. Assert visible choices, editor focus and no outgoing message until one deliberate selection
sends exactly one setting. Exercise each refusal and retry, partial names and values, outside dismissal, restored picks,
collisions, recall, resolved values and loss of room before redraw.

## Running this goal

First verify that the nearest Git worktree or jj workspace containing the session (including a Git file) is Farhelm,
root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. If it isn't, stop before writing anything, including a log.
Never fall back to an enclosing checkout. All repository paths start at the root of the checkout the executing session
runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, resolve the
`plan/reopen-bare-command-choices` record with `cargo xtask records path plan/reopen-bare-command-choices` and invoke
`agent-resumeable` on its resolved `log.md`. A missing log means a fresh start. Otherwise read it all, reconcile with
the current claim, Decisions, bookmarks and open PRs, and resume under steps 5–7. Keep handoff material in the record's
`notes/`. Follow `plans/.agents/outside-files.md` for settings and pushes.

Immediately after log setup, before delegation, follow the full resource watchdog protocol in `scode-build-goal`, “What
the goal file must contain”. Resolve its bundled `scripts/watchdog` with realpath. Put
`farhelm-plan-reopen-bare-command-choices-watchdog.json` in the parent directory of the executing checkout, outside the
record. Reconcile and stop any surviving sampler for this plan before starting your own. Verify alert, exit and stale
delivery with throwaway five-second runs. Arm observer before sampler using the skill's harness procedure or logged
background fallback. Sample every 60 seconds at default thresholds, covering checkout, home, system temporary directory,
status directory, session workspace for temporary files and any new worktree or build filesystem. Log paths, handles and
delivery method and carry them through handoffs. Run `check` before launches, on resume and at boundaries. Pause
launches on shortages or monitoring failure until corrected and checked, log unresolved blockers and stop owned monitors
at close.

Use no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate implementation or investigation to a weaker model or lower effort. Consider
bounded same-model, same-effort parallel work in isolated checkouts when useful. Integrate it yourself. The resume
check, cold reads of a block and report, spec-compliance review and final user-facing text review in `plans/AGENTS.md`,
“Sub-agents this file requires”, are exempt and keep their prescribed settings. Use `scode-harness-shellout` for
required models unavailable natively.

### Scope and decisions

Before a substantial departure or another round of repeated repairs, get a fresh-context review at your own model and
effort. Reuse an appropriate checkpoint. Give the reviewer the request, decisions, outline, constraints, relevant paths,
diff, proposed departure, why it's needed, simpler option ruled out and a private findings file. Use this charter.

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

Delegates leave unapproved mechanisms unbuilt and report dependencies, checks and gaps. Remove unnecessary machinery.
Log consequential choices and alternatives as DECISION. Never ask in conversation, even for optional work. Decide
routine forks within scope. For an uncovered approval, expanded scope, weaker guarantee or omitted requirement, finish
independent work and block under step 10. A review or log entry grants no authority. Apply any later scope reduction to
code and checks. Put useful context and possible follow-ups in the report.

### Draft PRs and review

Use `jjstack` for a linear stack of small draft PRs on step 6's `main@origin` base or this plan's own resumed stack.
Never build on another plan or rebase mid-run or before delivery. Use
`plan/reopen-bare-command-choices/<nn>-<short-name>`. Restructure the owning PR, including earlier runs, instead of
stacking corrections. Apply step 9 before each push. Never mark ready or merge. Only the queue script changes plan
state. Leave `plans/`, docs pages and screenshot specs untouched.

Follow `AGENTS.md`, “Conventional Commits”, “Changelog fragments” and “Tests and validation”, including targeted
regression checks and a final assessment of the combined diff. Remove the covered `TODO.md` entry in the last code PR.
Remove any open `review_feedback_queue/` item explicitly fixed in its fixing PR following that queue's rules.

Before finishing each PR require one fresh-context **Opus high** reviewer, with no author conversation. Supply checkout
root, range or bookmark, acceptance criteria, a private findings filename and the full test checklist for test changes.
Review general correctness, bugs, missed cases, invariants, goal compliance, design fit, simpler alternatives and
language idioms. Write findings only to that file, most severe first, with path, quoted code, defect and smallest fix.
Change nothing else, including VCS state. Address findings before moving on.

Done means the open draft stack passes every PR gate and meets the acceptance criteria and latest `## Decisions`, which
control on conflict. Finish reviews and deliver the report under step 11, then close under step 12.

## Spec compliance

Run `scripts/spec-for` on the actual paths and affected parts before editing. Check history, routing, consumers and
enforcement, and run `python3 -B scripts/spec-for check`. Apply every listed edit with the code it governs, keeping
summaries and details consistent. These routine changes follow directly from the settled request. No separate approval
is implied.

### Must honor

- R-QHC43 already defers setting choices to detail. Preserve command origin, menu and pick semantics, refusal of
  withdrawn picks, advertised values and /clear. R-JF35D requires checking every mention. No spelling changes.
- R-ATSYP, R-YC4WY, R-N40W8 and R-K1HWE keep the draft and identify the waiting form. Leave form and permission answer
  priority and guards intact.
- R-F8PMQ, R-67S0N, R-3K9DF, R-TVR0D, R-27FD6 and R-04EA0 preserve history, escaped identities and literal returned and
  dictated messages. R-A70GF, R-1S9PD and R-F20D9 preserve chips and unrelated recovery notes.
- R-0GZCQ, R-R6TZG and R-KJ5VF require actionable accessible errors and consistent equivalent actions.
- R-Y35VV, R-6V6DF, R-REG31, R-9GM3R, R-G9FHQ and R-7Q1B1 preserve ordinary fresh Enter, keyboard highlight, dictation,
  Escape and Tab. R-35JH4, R-RWZ0K and R-JARBF preserve gesture-owned, non-focusing capped opening. R-G9KB0, R-5NHH8,
  R-YT23K and R-P2EH0 keep presentation and early-key rules.
- R-T2TN6, R-T7BJX and R-VE9DD — Exercise keyboard behavior and drawn geometry.
- R-F64VS, R-SMCM7, R-4DGJ9 — Preserve confirmed decisions and keep related rules consistent.
- R-07RYQ, R-9K1CK, R-RBT5F, R-40VYY, R-1AA63, R-J71VR, R-GF2M4, R-2J825 — Keep accessible names escaped and protect
  composition, draft, focus and action targets.
- R-X9JFN, R-X7RG1, R-7W585, R-TS3VJ, R-9B0KF, R-17VXP, R-7H6BW — Respect dismissal, presentation, fresh keys and repeat
  handling.
- R-W4PPP, R-BKMZE, R-3G09N, R-1A6DV, R-HCKBW, R-A6JEC — Preserve editor-driven navigation, shared setting actions,
  layers, host refusal and persistence on acceptance only.

### Must change

In crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md, R-51AQN summary currently says “Open the never-focus menu on
one-line `/` edits, running a picked setting command or Enter on a fragment after dismissal without Escape (limits in
detail).” Replace with “Open the never-focus menu on one-line `/` edits, running a picked setting command or Enter on a
matching fragment after dismissal without Escape. Enter on typed bare `/model` or `/effort`, trailing spaces included,
requests choices even after Escape. Keep the draft and explain missing choices, a waiting form or too little room
(history and presentation limits in detail).”

In the detail replace “Include unfinished choices (`/model `, `/model p`). Whole offered commands and resolved choices
take one Enter. Running a picked `/model` or `/effort` fills it in. Open choices even after dismissal unless short of
room, walking history or awaiting a form.” with “Include unfinished values such as `/model p`. Whole offered commands
and resolved choices take one Enter. A typed bare `/model` or `/effort` with optional trailing spaces is complete. With
the menu closed, Enter on either requests choices even after Escape. Running a picked setting command also requests
choices. Neither sends anything. Keep the draft and explain a waiting form, missing setting or choices, or too little
room before filling anything. Otherwise fill in the command and open its choices. Never open choices during a history
walk.” Replace “While one waits refuse `/clear` and list choices, which the host refuses.” with “While one waits refuse
`/clear` and bare requests for choices locally. The host refuses submitted setting values.”

In the same module's CONTRACT.md, R-P8XKC summary currently says “A still-matching typed fragment reopens the menu on
Enter only after a close without Escape, with room and no form waiting.” Keep that sentence and add “Once R-51AQN's
presentation checks leave Enter to the draft, outside a history walk, Enter on typed bare `/model` or `/effort`,
trailing spaces included, opens choices even after Escape or explains what prevents it, sending nothing.” In the detail
replace “`/model` and `/effort` still go to the host, which refuses them.” with “Bare `/model` and `/effort` requests
keep the draft and get the same explanation locally. Submitted setting values still go to the host, which refuses them.”

### Concern checks

R-3BX7G and R-6D400 — No change to supervisor or host wire formats, snapshots or negotiation. R-ZM4W8 and R-QMPWJ — No
change to persisted data, defaults, restart survival or requirements on older sessions. R-RDJKN and R-C5698 — No change
to release services, installer or updater layout, uninstall reads or the Mac bundle. No new connection, credentials,
trust decision, destructive action or branch outside the harness and provider maps. No change to the taught agent CLI or
terminal content.

Run the whole-stack spec-compliance review once under `plans/.agents/executing.md`, “Executing one plan”, step 11. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”. Block under step 10 for any unlisted rule change needing the
maintainer. Verified local wording and spec corrections do not restart ordinary review, scope reassessment or unaffected
runtime checks.

## Release note

No release note now; ask during the release.
