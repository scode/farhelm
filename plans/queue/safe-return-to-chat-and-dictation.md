# Return safely from approvals and keep new dictation failures visible

## Requests and acceptance criteria

The maintainer adopted these follow-ups in the landed review of #7181, #7218, #7219, #7220, #7221, #7222. They are the
scope of this plan.

- **Returning to chat.** Leaving an approval or its warning can put Enter on Submit or an unfinished prompt when the
  previous button disappears or is skipped. Land on the question frame or transcript instead. Move back to send. A
  still-available editor you came from keeps your cursor. Terminal sessions still return to the terminal, where Enter
  can run a command. From plan `safe-session-focus`.
- **Live dictation.** Returning from an approval or warning can focus Cancel and let Enter erase new speech. Skip Cancel
  on return. Deliberate clicks and Escape still discard speech. From plan `safe-session-focus`.
- **Add host.** Cancelling Add host or its setup confirmation opened from an approval can return to Discard. Skip
  Discard and Stop turn when restoring focus, including on expiry or reopening. If the previous control is unsafe,
  return to the question frame or transcript in chat, or the terminal in a terminal session. Selecting Discard again
  costs a step. In a rare dialog timing case Tab still gets you back to its controls. From plan `safe-session-focus`.
- **Hide notice.** A click begun while the recording looked saved can hide a new failure. Require a fresh press after
  the warning appears, keeping keyboard focus on Hide notice. Close the existing feedback item with the fix. You can
  still hide the warning deliberately and lose unsaved speech on Quit. From plan `protect-dictated-speech`.

## Proposed implementation and verification

1. Extend the existing return order in focus.rs and layers.rs. Keep an eligible opener and caret, next-card Copy ID and
   neutral editor destinations in their current order. On missing or skipped page controls use the matching drawn
   card_home before ordinary home, including first-frame recovery. An engaged question already supplies a neutral frame.
   A draft (even files alone) or untouched question supplies the transcript. Preserve empty chat, terminal and ordinary
   navigation. Carry the approval origin through Add host, confirmation, expiry and reopening after refusal, including
   nested Quit. Keep ordinary Add and Settings alone. Mark Cancel in voice/overlay.rs as discarding while opening the
   microphone or listening, including continuation. Stop turn still depends on unsent answers. Exercise the returns,
   including minimized answers, through redraw and fresh Enter after the guard expires. Check withdrawal, the accepted
   pre-draw Tab case, deliberate discard, Escape priority, editor and terminal input.
2. In the main view use the existing prompt ActionFrame and shown_before_press check on the recording ID and saved flag.
   Keep the control ID stable. A release can also reach the old handler before redraw, so compare the captured state
   with the live recording at dismissal. Keep prompt handling outside voice. Test both failure timings, unchanged
   redraw, keyboard focus and deliberate re-hide. Resolve recording-hide-before-failure.md with this PR.

## Running this plan

First confirm the nearest checkout containing your working directory (including a Git worktree with a .git file or a jj
workspace) has a remote for `scode/farhelm` on GitHub. Match host, owner and repo across SSH and HTTPS. On mismatch stop
before writing anything, even a log. Never try an enclosing checkout. Report a mismatch and require a restart in a
Farhelm checkout. All project paths are relative to the root of the checkout the executing session runs in.

Use `agent-resumeable` with the absolute path of log.md in the directory from
`cargo xtask records path plan/safe-return-to-chat-and-dictation` after claiming. Follow plans/.agents/outside-files.md.
If it exists read the whole log, check it against VCS and open PRs and resume. Otherwise start fresh. Record
consequential decisions as DECISION with alternatives as they happen.

Immediately after resuming or starting, before delegating, start the resource watchdog below. Use no-workhorse mode.
Stop any active galaxy-brain orchestration. Never invoke, load or follow scode-galaxy-brain or scode-model-routing.
Never delegate implementation to a weaker model or lower effort. Consider parallel same-model, same-effort help where it
saves time without losing quality, isolating writers in separate worktrees or workspaces and integrating their work
yourself. Use scode-harness-shellout when the required model isn't available natively. The required resume check, cold
reads of blocks and reports, spec review and user-facing text review in plans/AGENTS.md are exempt and retain their
requirements. So does the PR gate below.

### Resource watchdog

Use `scripts/watchdog` beside the installed scode-build-goal skill, resolving its real path. Keep
`farhelm-plan-safe-return-to-chat-and-dictation-watchdog.json` in the executing checkout's parent, outside the record.
Follow that skill's “Resource watchdog” instructions for verification, launch, operation, recovery and shutdown. Log
handles, delivery mechanism, status and paths across handoffs. Reconcile existing monitors on resume. Stop the earlier
sampler via its recorded handle or verified status PID before replacing it.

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
`plan/safe-return-to-chat-and-dictation/<nn>-<short-name>`. Restructure existing PRs rather than stacking corrections.
Keep claim and record checks before pushes. Never mark ready, merge or edit plans/. Follow AGENTS.md for commit wording,
changelog fragments and validation. Keep website docs and screenshot specs out of scope. Remove every covered TODO in
the last PR.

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

- R-1AA63, R-GF2M4, R-8E0C9, R-V4P1S, R-54J4H, R-613A0 — no unsolicited focus, existing shortcut and next-card rules.
- R-QTNR6, R-RBT5F, R-59R82, R-CAC7H, R-S0XCJ, R-KE5VJ, R-RVVD7, R-GWJA3 — preserve caret and ordinary navigation,
  terminal and session homes.
- R-Y35VV, R-6V6DF, R-9K1CK, R-REG31, R-RPNXY, R-2J825, R-JM7S7 — existing fresh, held, composition, double-click and
  default-action rules.
- R-1Q5TH, R-FSJA7, R-HHRNV, R-YNKQ8, R-4PAGG, R-KR9GC, R-2805S, R-W4PPP, R-M8STH, R-R42A3 — preserve modal isolation,
  initial focus, keyboard reach and exceptions.
- R-R6TZG, R-AMCX3 — warning and state accessibility and announcements.
- R-G9KB0, R-5NHH8, R-YT23K, R-XRNS6, R-MJERP, R-NX2GG — shown-target and named guards despite early input.
- R-2P4J5, R-6VHWT, R-EF4P7 — cancellation priority, continuation, live controls and warning.
- R-X7RG1, R-P1QYF, R-7W585, R-DBKX9, R-KB711, R-6E7NY, R-SH3DN, R-9B0KF, R-35JH4, R-X9JFN, R-6Z885, R-HW2AY — existing
  Escape order, layer ownership, closes and recovery.
- R-3G09N, R-YNWCW, R-8JN3P, R-4PRNS, R-JTDP4, R-Z5KZB, R-PB8A8, R-XNZ0F, R-48FS7, R-PNXHJ — preserve stacking and
  notice ownership.
- R-YC4WY, R-N40W8, R-P8XKC, R-40VYY, R-7Q1B1, R-K1HWE, R-DBDAA — ordinary form, prompt, permissions, Stop and guard
  behavior.
- R-45V35, R-TK8NV, R-W310D, R-JAXZF — preserve other host and dialog behavior.
- R-1CA9Z, R-T2TN6, R-F8C4B, R-SAMRN, R-N05K3, R-HSMRA, R-T7BJX, R-9CBSD, R-RQX27, R-6A4K7 — shared owners, domain
  identities and deterministic active-window tests.
- R-8E0C9, R-V4P1S, R-DJG9G. Preserve moved-on checks on a late reopen or follow-up.
- R-JB20V, R-45V35. Host dialogs over Sessions remain reachable in short windows. No host-panel change needed.
- R-PEB3G, R-3YG60. Keep ordinary Add host, one answer key and the shared pause.
- R-V116B, R-EK3W9, R-PF3M9. Keep expiry, late Allow closure, receipt check and setup confirmation through reopen.
- R-J71VR, R-MGT79. Only coordinator moves focus, no area-deferred moves.
- R-60DWB, R-C6Q1P. Closing uses actual prior focus and the R-DK175 exceptions, ordinary resting place unchanged.
- R-8GH0R, R-XBPQ5. One drawn focus in bounds, including stray recovery as a card disappears.
- R-RW94D, R-895Y0, R-57V6P. Newer moves win, only safe named replacements, no late steals.
- R-QA2VK. Keyboard ring follows input modality.
- R-4PRNS, R-8JZA6. Preserve the tunnel warning's raising and ordinary landing help.
- R-BTVHC. Retain safe confirmation targets, including owner-provided inline destinations.
- R-TS3VJ. If using the shown-snapshot check, a superseded frame's callback cannot admit a different state.
- R-Q56DY, R-N004A. Reuse owned neutral stops and delimit their keys by focus.
- R-CEG08, R-665XY. Keep keyboard synthetic clicks separate and never revive an unavailable press.
- R-P8XKC, R-CZFGC. Preserve deliberate editor send, including attachment alone, and the visible session's home
  identity.
- R-22S1P, R-37E83. Preserve continuation rollback and first-failure redraw with permanent unsaved state.
- R-51X61. Check moved-on for late opens and preserve owner closes.
- R-RF83A. Retain cancellation of a pending setup check when Add closes.
- R-KJ5VF, R-0GZCQ, R-569FE. Same actions retain shared state. Keep the actionable save failure visible against an
  ordinary accidental stale click.
- R-WSGMQ Keep waiting cards independently usable and hold back direct-agent answers while any wait.
- R-3C414 Preserve unrelated work during approval waits.
- R-8H1WV Preserve current card selection and succession.
- R-ZGZWJ Keep card scrolling independent of focus.
- R-DKHMF Preserve expiry and removal.
- R-6DGH0 Keep the answer pause and click restrictions.
- R-M5KBT Require the user's own Allow for host changes.
- R-KWAT6 Preserve the card's offered choices.
- R-AHDMD Do not replay a lost answer.
- R-XVDJH Reopened Add is an ordinary add.
- R-DS99D Leave the answer payload intact.
- R-98CDX Preserve pending collection and answer semantics.
- R-6CE4M Only act on what the card shows.
- R-ATSYP Keep prompt and stop keys where they belong.
- R-GB343 Shell tabs remain terminals.
- R-GTEKC Track through the coordinator.
- R-FZ5CF Use the coordinator's one waiting slot.
- R-V4D20 Keep in-layer moves within the coordinator.
- R-STXSN — Surface conflicts with product rules.
- R-SMCM7 — Keep the adopted decisions distinct from implementation evidence.
- R-F64VS — Preserve confirmed behavior outside the explicit choices.
- R-4DGJ9 — Reconcile each affected detail with the decision.
- R-48XTJ — Keep shared behavior independent of harness and provider.
- R-765KA — Keep narrower exceptions in force.
- R-4XB1H — Reveal by the least distance.
- R-R3P45 — Preserve terminal keys and dictation cancellation.
- R-TQE7R — Only a drawn home qualifies.
- R-WRNKE — Retain platform press rules.
- R-MC09V — Keep platform Tab reach and exceptions.
- R-B6QNX — Keep after-close guards scoped and timed.
- R-TJPYT — Held Enter cannot cross the handoff.
- R-WDPFA — Count the press before acting.
- R-M4H51 — Redraw focus lost during a frame.
- R-2ZY9Q — Preserve stop keys and accessibility.
- R-4VRJV — Restart the card pause on relevant changes.
- R-XKQCM — Do not queue refused opens.
- R-P1Y6J — Keep the approval slot and drawing order.
- R-CJBKS — Preserve the consent claim and suppress follow-up on retirement.
- R-P4Z9C — Arrival opens nothing and takes no focus.
- R-G4PW5 — Opening grants nothing and respects existing work.
- R-DJJX6 — Preserve Allow and Deny meanings.
- R-BMVF5 — A late or refused answer starts nothing.
- R-K4QZE — An agent add always asks before installation.
- R-GAN9M — Cancel after acceptance sends no second answer.
- R-NM54E — Keep the tunnel warning.
- R-H800G — Keep the holder authoritative.
- R-0Y33Y — Preserve interaction accounting.

### Must change

Make these edits in the PR that affects each rule. Preserve the other clauses and keep enforcement references current.
These edits follow directly from the settled behavior.

Apply R-3J7J9 with Hide notice and the other four edits with keyboard return.

1. R-DK175. In the summary replace “and approval-card dialogs or warnings closing over confirmations or menus, and
   approval-card warnings returning to a control that would discard edits, withdraw unsent answers or delete a kept
   recording, R-EN4P4” with “and the safe returns from approval-card dialogs and warnings over confirmations or menus,
   when the previous control is missing in chat or when returning would discard work, R-EN4P4”. In detail replace “Also
   follow R-EN4P4 when a warning opened from an approval card would return to a control that discards unsaved work,
   withdraws unsent answers or deletes a kept recording, even outside a confirmation or menu.” with “Also follow R-EN4P4
   when a dialog or warning opened from an approval card would return to a control that discards unsaved work, withdraws
   unsent answers, cancels live dictation or deletes a kept recording, even outside a confirmation or menu. This
   includes Add host, its setup confirmation and Add host reopened after refusal. Use the same chat fallback when the
   previous control is gone.”
2. R-EN4P4. In the summary replace “If Enter at home would submit or discard the writing or an unsent answer, use a
   neutral control in the same editor.” with “On a page fallback from a card or its dialog or warning, keep the editor’s
   neutral return if available. Otherwise, with a missing or skipped control in chat, use the neutral question frame for
   a question the user took up, or the transcript for a draft or untouched open question.” In detail replace “When
   skipping a control that discards writing or withdraws an unsent answer, use a neutral control in the same editor if
   Enter at home would submit or discard the writing or an unsent answer.” with “Keep a still-available safe control,
   including the editor or answer field the user left. When skipping a destructive control, prefer its own editor’s
   neutral return. If a missing or skipped control would otherwise send focus home in chat, use the neutral question
   frame for an open question the user took up, or the transcript for a draft or untouched open question. Enter there
   sends nothing even after the guard expires. Keep ordinary home elsewhere, including the terminal.” In both summary
   and detail replace “Use the same safe order when a warning opened from a card would return to a control that discards
   unsaved work, withdraws unsent answers or deletes a kept recording, including in an editor or on the page.” with “For
   any card dialog or warning, including Add host, its setup confirmation and a reopened Add host, also protect returns
   to controls that discard work, withdraw unsent answers, cancel live dictation or delete a kept recording in an editor
   or on the page. Apply the page fallback when the prior control disappears, including on the first frame after
   closing.” Keep the Stop turn group and safe opener clauses.
3. R-3J7J9. No current rule on overlapping presses. After “unless the session is gone” in the summary and “and can be
   hidden again” in detail add “Hide notice requires a press begun on the same recording with its current save status
   already shown. If saving fails before release, even before the next redraw, require a fresh press after the warning
   appears. Keep keyboard focus on Hide notice if it was there.” This leaves the gone-session exception and ordinary
   re-hide intact.

- R-XY93X, crates/gui/farhelm-gui/src/components/CONTRACT.md. In the summary replace “Discard buttons that throw away a
  kept recording or unsaved edits,” with “Discard buttons that throw away a kept recording or unsaved edits, Cancel on a
  live recording,”. In detail replace “This includes Cancel, ‹ Credentials and header Close when they immediately drop
  writing.” with “This includes Cancel on a live recording, even while the microphone opens or when only the new part
  would be lost (R-2P4J5). It also includes Cancel, ‹ Credentials and header Close when they immediately drop writing.”
  Keep the rest, including the conditional Stop turn mark. The December 28 component history judges exits by loss, and
  R-22S1P specifies what Cancel loses.
- R-BTVHC, crates/gui/farhelm-gui/src/prompt/CONTRACT.md. Detail only. Replace “On the page, focus goes home instead of
  back to a destructive answer (R-EN4P4).” with “On the page, skip a destructive answer and use the page fallback in
  R-EN4P4.” Keep the summary and the new-host confirmation's neutral destination from the December 28 history. No change
  to where setup starts. Authority is #7181 and the corresponding R-EN4P4 edit.

### Concern checklist

- R-3BX7G no. No messages, versions, defaults or snapshots.
- R-6D400 no. No long-lived host or stream changes.
- R-RDJKN no. No site fetches, publication or feedback endpoint changes.
- R-ZM4W8 no. No file or persisted meaning or restart change. Hide remains local.
- R-QMPWJ no. No running session, resumed input or path compatibility change.
- R-C5698 no. No installer, updater, Mac layout or release changes.
- CLI and terminal no. No command or TUI change. Intentional fresh terminal keys still reach the program.
- Network, credentials, trust and destructive actions no. Same consent checks and intentional cancellation. Only
  inadvertent activation is prevented.
- Harness or provider branch no. Generic focus and notice paths.
- Short UI operations yes. Focus restoration and Hide are synchronous. The existing modal Add and confirmation,
  operation key, answer pause and warning save hold remain. Card availability is required by R-WSGMQ. Recording writes
  already run in the background under R-37E83. No new overlap.

## Release note

No release note needed.
