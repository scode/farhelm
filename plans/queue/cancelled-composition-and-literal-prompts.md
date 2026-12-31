# Keep returned and recalled messages literal after cancelling composition

## Requests and acceptance criteria

The maintainer adopted these follow-ups in the landed review of #7280. They are the scope of this plan.

- **Keep a returned /clear literal after cancelling composition.** Preserve the message when the next edit leaves the
  first word alone. Test this and intentional replacement of that word in returned and recalled messages. From plan
  `ime-cancel-upload-returned-clear`.

## Proposed implementation and verification

One GUI PR. Exercise the existing input method handlers with an empty marked update and cancellation followed by a
space, including without uploads. Assert what Enter actually sends and whether it requests a clear. Distinguish the
unconfirmed live symptom from what the tests establish.

Trace Kit's edit ranges through TextInputState::subscribe_composer_edits to the direct agent view and its existing draft
kind check. Preserve the actual committed edit boundary there when cancellation would otherwise attribute a
whole-document edit to the next keystroke. Use the existing editor notifications and composition state. Comparing only
the final text loses intentional identical replacements. Cover an identical paste over the name, suffix edits and real
commits. Keep leading whitespace and first-word extensions as edits under R-51AQN. Retain the upload, remount,
selection, history and command permission guards. No new command handling, stored state or protocol. If the supported
event sequence already works, retain regression coverage and report the evidence without speculative code. If the editor
dependency cannot distinguish the cases, block on the concrete tradeoff before relaxing either guarantee.

Use tests beside text_input and direct_agent and run the affected groups. Update enforcement references for R-51AQN
where applicable, preserving its meaning and R-QHC43. Remove the TODO in this PR.

## Running this plan

First confirm the nearest checkout containing your working directory (including a Git worktree with a .git file or a jj
workspace) has a remote for `scode/farhelm` on GitHub. Match host, owner and repo across SSH and HTTPS. On mismatch stop
before writing anything, even a log. Never try an enclosing checkout. Report a mismatch and require a restart in a
Farhelm checkout. All project paths are relative to the root of the checkout the executing session runs in.

Use `agent-resumeable` with the absolute path of log.md in the directory from
`cargo xtask records path plan/cancelled-composition-and-literal-prompts` after claiming. Follow
plans/.agents/outside-files.md. If it exists read the whole log, check it against VCS and open PRs and resume. Otherwise
start fresh. Record consequential decisions as DECISION with alternatives as they happen.

Immediately after resuming or starting, before delegating, start the resource watchdog below. Use no-workhorse mode.
Stop any active galaxy-brain orchestration. Never invoke, load or follow scode-galaxy-brain or scode-model-routing.
Never delegate implementation to a weaker model or lower effort. Consider parallel same-model, same-effort help where it
saves time without losing quality, isolating writers in separate worktrees or workspaces and integrating their work
yourself. Use scode-harness-shellout when the required model isn't available natively. The required resume check, cold
reads of blocks and reports, spec review and user-facing text review in plans/AGENTS.md are exempt and retain their
requirements. So does the PR gate below.

### Resource watchdog

Use `scripts/watchdog` beside the installed scode-build-goal skill, resolving its real path. Keep
`farhelm-plan-cancelled-composition-and-literal-prompts-watchdog.json` in the executing checkout's parent, outside the
record. Follow that skill's “Resource watchdog” instructions for verification, launch, operation, recovery and shutdown.
Log handles, delivery mechanism, status and paths across handoffs. Reconcile existing monitors on resume. Stop the
earlier sampler via its recorded handle or verified status PID before replacing it.

Prove delivery on fresh scratch files at five-second intervals with synthetic alert, sampler death and a stall after two
samples. Stop the trials. Start observe before sample. In Codex use separate skillette-codex-wake-on-exit runs with
--exit-on-event on observe. Acknowledge and rearm on events. In Claude Code use paired 30-minute Monitors and rearm both
together. If unavailable or verification fails, log why and run sample in the background with explicit check at launches
and boundaries. Without Deno pause launches. Sample every 60 seconds at default disk and memory thresholds. Watch
checkout, home, system temp, status directory and scratch. Restart with any additional filesystem used for worktrees or
builds.

Run check immediately, before each workload and at boundaries. Pause launches on shortage or monitor failure. Address
alerts by freeing owned finished work or stopping the responsible worker. Recover dead or stale monitors without
duplicate writers, check again and resume only when healthy. Log unresolved failures and follow the skill's retry
limits. Stop owned monitors at close.

### Scope and review

The requested behavior and the rules below bind the work. The outline is a proposal. Resolve routine choices within
scope and log them. Remove needless machinery. Before a substantial departure, or another round of repeated fixes to one
component, get a fresh independent reassessment at your own model and effort. Supply the request, decisions, outline,
current diff, proposed departure, reason, rejected simpler alternative and private findings path. Use this charter.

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

Keep delegated work within the outline. Have delegates report dependencies and incomplete work before building any
unapproved mechanism. Continue independent work. A scope expansion, weaker guarantee, dropped requirement or decision
only the maintainer can make without an agreed fallback requires blocking under plans/.agents/executing.md step 10.
Never ask in conversation, even for optional work. Put observations and possible follow-ups in the report. Neither a
review nor the log authorizes a change.

Use jjstack for a linear stack of small reviewable draft PRs. Follow plans/.agents/executing.md steps 5–12, starting on
main@origin or resuming this plan's own rebased stack. Stay on that base. Use
`plan/cancelled-composition-and-literal-prompts/<nn>-<short-name>`. Restructure existing PRs rather than stacking
corrections. Keep claim and record checks before pushes. Never mark ready, merge or edit plans/. Follow AGENTS.md for
commit wording, changelog fragments and validation. Keep website docs and screenshot specs out of scope. Remove every
covered TODO in the last PR.

Before finishing each PR, require one fresh-context **Opus at high effort** reviewer. Supply the actual repo root,
commit range or bookmark, acceptance criteria, private findings file and the following charter. Review the PR for
correctness, bugs, unhandled cases, broken invariants, adherence to the goal, design fit, simpler alternatives and
idiomatic code. Report most severe first with file, quoted code, problem and smallest fix. Write only the findings file.
Change no VCS state. Resolve findings before moving on.

The goal is complete when the open stack meets the criteria and latest Decisions and every PR has passed its gate.
Follow step 11 for the final whole-stack reviews and delivery report, then close under step 12.

## Spec compliance

Run the whole-stack review once under plans/.agents/executing.md step 11. Apply “Repeating a review” in
.agents/spec-compliance-review.md. Verified local text and spec corrections do not restart ordinary review, scope
reassessment or unaffected checks. Block on any unlisted change that needs maintainer approval unless a later Decision
covers it.

### Must honor

- R-51AQN — distinguish touches to the first word including leading whitespace, extensions and identical replacement
  from untouched words. Retain picks and composition guards.
- R-QHC43 — run only deliberate eligible commands under existing presentation and permission checks.
- R-ATSYP — returned prompts stay messages without opening a menu. Preserve recall and selections.
- R-P2FZ3 — keep editing local.
- R-P8XKC — Enter follows draft meaning and ordinary submission guards.
- R-A70GF — keep the returned message and its files together, with no automatic resend.
- R-F8PMQ — persist meaning across remounts and preserve the set-aside draft when a real edit ends a walk.
- R-3K9DF — send the returned message as shown.
- R-67S0N — retain escaped first words and hidden-character disclosure.
- R-K1HWE — keep composition and answer guards.
- R-1S9PD — apply upload completions once to the owning draft.
- R-04EA0 — keep dictation ranges on their own text.
- R-27FD6 — preserve composition and literal preambles.
- R-FSQB0 — uploads leave typing live.
- R-DEXZZ — respect the read-only editor.
- R-D4YBF — retain composition reveal independently of committed edits.
- R-5W6NH — dropped pastes cannot count as replacements.
- R-SEXFD — keep Kit specifics inside components.
- R-BN6N3 — use existing Kit text input support.
- R-0M22M — use child events.
- R-T2TN6 — verify behavior automatically.
- R-RQX27 — exercise production behavior under test.
- R-T7BJX — allow effects to flush outside updates and render before inspecting.
- R-HSMRA — use the ordered in-process channel and GPUI scheduler.
- R-N40W8 — Preserve answer selection resets and never answer with chat Enter.
- R-0HQSX — Keep the draft through remount and respect read-only state.
- R-MQKCY — Preserve recording identity and valid instruction ranges.
- R-52JBW — Use the focused input handler.
- R-119V8 — Only a real clear requests a new conversation.
- R-QEZRK — Each new submission has its own ID.
- R-Q6JN1 — Preserve recording metadata and valid ranges.
- R-MQ6EB — Keep verified attachment paths.
- R-7KWMV — Preserve encoded prompt limits.
- R-HCKBW — Preserve viewer and permission checks.
- R-569FE — Prevent accidental activation.
- R-KJ5VF — Keep one shared operation state.
- R-0GZCQ — Preserve refusal feedback.
- R-F64VS — Respect prior decisions.
- R-QDBET — Stay in the Rust workspace.
- R-5HAG9 — Keep the desktop runtime Rust-only.
- R-48XTJ — Keep shared handling independent of harness and provider.
- R-K9N6P — Use no new provider interface.

### Must change

Make these edits in the PR that affects each rule. Preserve the other clauses and keep enforcement references current.
These edits follow directly from the settled behavior.

In crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md R-51AQN qualify “Open the never-focus menu on one-line `/`
edits” by adding “A message opens no menu until its first word is edited, including leading whitespace, a word extension
or an identical paste over it.” This follows the existing detail and R-QHC43. Keep the detail intact.

### Concern checklist

- R-3BX7G — No. The GUI chooses between two existing inputs. Neither shape, meaning nor peer acceptance changes. No
  fixture change.
- R-6D400 — No host, tag, checkpoint, negotiation or replay change.
- R-RDJKN — No site or feedback change.
- R-ZM4W8 — No stored data, defaults or restart lifetime change.
- R-QMPWJ — No changed paths or acceptance for old sessions or resumed conversations.
- R-C5698 — No installer, updater, bundle or release change.
- CLI and terminal — No. Direct chat uses the existing structured prompt route.
- Network, credentials, trust and destructive actions — No new action or authority. Existing clear guards remain.
- Harness and provider branches — None.
- Short UI operations — The editor decides the current edit synchronously before dispatch. No asynchronous work or new
  overlap. Existing queueing and clear waits stay under R-ATSYP and R-QHC43.

## Release note

No release note needed.
