# Keep unseen download results when the session view disappears

## Settled goal

- **Keep unseen download results when the session view disappears.** Keep a fading save covered by involuntary
  disconnection, including final name and open error, without a banner. Carry undismissed terminal and chat failures on
  sidebar departure until Downloads opens and closes. Never recreate cleared failures, duplicate retained hidden tabs or
  retain successes on voluntary switches. From plan `active-downloads-list`.

## Implementation and acceptance

Start in `crates/gui/farhelm-gui/src/terminal/files/download.rs`, `crates/gui/farhelm-gui/src/store/downloads.rs`,
`crates/gui/farhelm-gui/src/terminal/files/tests.rs`, `crates/gui/farhelm-gui/src/direct_agent/tests.rs`,
`crates/gui/farhelm-gui/src/terminal/set.rs`, `crates/gui/farhelm-gui/src/terminal/attached.rs`,
`crates/gui/farhelm-gui/src/direct_agent/links.rs`, `crates/gui/farhelm-gui/src/direct_agent/view.rs`,
`crates/gui/farhelm-gui/src/session_pane.rs`, `crates/gui/farhelm-gui/src/session_pane/tests.rs`.

1. Reuse the finished occurrence in `Status::if_replaced` and hand it to `keep` at most once. It already carries the
   final no-clobber path, session title, open outcome and identity. An empty option can mean Downloads already showed
   and cleared the row. Never reconstruct one from the failure notices.
2. When involuntary disconnection obscures a still-fading visible save, transfer it before the line disappears, without
   posting a success banner. Cover a reconnecting stream scrim, unreachable-host dimming and whole-window reset before
   teardown. Test all three. Distinguish finished data from in-flight work. Capture prior visibility at the owner
   because `set_inert` can visit hidden tabs too. Preserve existing failure-to-notice promotion and removal of matching
   waiting rows.
3. On actual sidebar departure, before dropping or parking the session, move undismissed failed downloads from terminal
   and chat into Downloads. Include parked chat. Account for retained hidden surfaces without duplicating an occurrence
   or leaving a second report on return. Separate this from ordinary tab hiding, generic parking and recovery. Remove
   the transferred save failure from the line and pending notice sources on retained surfaces even if the waiting
   occurrence was already cleared. Leave copy outcomes alone. Never retain a success solely for a voluntary switch.
4. Test both surfaces with a final renamed save and failed open interrupted before fade, after fade, on a hidden tab and
   across reset. Test sidebar departure, return and another departure with a failure, already dismissed, previously
   waiting, replaced and previously seen results. Assert one row, no resurrection after user close following actual row
   visibility, no clearing offscreen or on reset, no extra notice and unchanged background, cancellation and Quit
   behavior. Include the rule edits and test references in this PR.

## Run and resume

First verify that the checkout the executing session runs in is Farhelm. Use the nearest Git worktree or jj workspace (a
Git file counts), with root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop without writing,
including the log. Never try an enclosing checkout. Use paths relative to that root.

Follow `plans/AGENTS.md` and the executor reading list, including `plans/.agents/executing.md`, “Executing one plan”.
After claim read the fresh goal and Decisions. Resolve `plan/retain-covered-download-results` with
`cargo xtask records path plan/retain-covered-download-results` and invoke `agent-resumeable` with the resolved path to
its `log.md`. Start fresh only if absent. Otherwise read it all and reconcile notes, actual work, open PRs and Decisions
before resuming. Follow steps 5–7 including the independent check of where this stands. Keep handoff material in the
record's `notes/` and follow `plans/.agents/outside-files.md`, “When records are pushed”.

No-workhorse mode is explicit. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate your own work to a weaker model or lower effort. Consider same-model, same-effort
parallel work if it helps, in separate workspaces for writers. Own integration and all PRs. Exempt the required resume
check, cold reads of blocks and reports, spec and user-facing text reviews under `plans/AGENTS.md`, “Sub-agents this
file requires”, and the gates below. Launch natively or use `scode-harness-shellout` when unavailable natively. Keep the
specified models and efforts.

### Resource watchdog

Immediately after log setup, before any delegation, follow `scode-build-goal`, “What the goal file must contain”,
Resource watchdog in full. Resolve that skill's `scripts/watchdog` with realpath. Use
`farhelm-plan-retain-covered-download-results-watchdog.json` in the parent directory of the executing checkout, outside
the record. Reconcile and stop the previous owned monitors by recorded handles or verified sampler pid before starting
your own. Log handles, paths, delivery method and running state for handoff.

Verify each session on disposable status files at five seconds with synthetic alert, killed sampler exit and stall after
two samples (STALE within two intervals of the miss). Stop the probes. Arm observe before sample, then check. Use paired
30-minute Claude Code Monitors, rearming together on expiry. In interactive Codex use separate
skillette-codex-wake-on-exit runs with observe `--exit-on-event`, acknowledge and rearm on events. Ignore unrelated
callbacks. For exec, unavailable callbacks or failed verification log the fallback and use a background sampler with
boundary checks. Without Deno pause launches.

Sample every 60 seconds with a `--path` each for checkout, home, system temporary directory, status directory and
session scratch, restarting to add worktrees or builds on other filesystems. Use default disk and memory thresholds
including cgroups. Run `check --status <file>` before every workload launch and at returns, PR boundaries and handoffs.
On ALERT, WORSE, stale, exit, read failure or failed check pause launches. Reclaim only owned disposable output or stop
responsible owned work. Inspect missed alerts, stop hung samplers before restarting and restore monitoring. Log
persistent failure as a blocker and retry only at a natural boundary. Resume only on passing check. Stop owned monitors
at step 12.

## Scope and delivery

The outline proposes the smallest change. The TODO and later Decisions settle behavior. Before substantial departure or
another round of repeated repairs get a fresh review at your model and effort. Supply request, decisions, outline, diff,
proposed change, why needed and simpler alternative ruled out. Bound delegates to the outline and have them report
unexpected dependencies and unfinished checks before building anything extra. Use this charter.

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

Never ask in conversation, even to offer an option. Decide routine forks and log consequential choices and alternatives
as DECISION. Continue independent work. If scope, a weaker guarantee or missing approval needs the maintainer, follow
step 10 including cold read and queue block. Put caveats and possible follow-ups in the report.

Aim for one small PR. Use `jjstack` for a linear stack of draft PRs on step 6's `main@origin` base, resuming only this
plan's own open PRs. No mid-run or pre-delivery rebase. Use `plan/retain-covered-download-results/<nn>-<short-name>`.
Restructure corrections into the owning PR including on resume. Before every bookmark push verify the claim with
`queue status` and push records per step 9. Never mark ready or merge. Follow `AGENTS.md`, “Conventional Commits”,
“Changelog fragments” and “Tests and validation”, including targeted recorded checks. Keep this release answer intact.
Remove the quoted TODO.md entry in the last code PR and remove any open `review_feedback_queue/` item explicitly fixed
in the PR fixing it under its own rules. Leave `plans/` to the queue script. Leave website docs pages and
`scripts/docs-shots/` alone.

Before finishing each PR require one fresh-context **Opus high** reviewer with no author conversation. Give the runtime
checkout root, range or bookmark, goal, a private findings file and the full test-authoring checklist verbatim for test
changes. Review correctness, bugs, missed cases, invariants and acceptance, design fit, simpler options and idiomatic
code. Report most severe first with file, quoted code, problem and smallest fix. Write only findings and touch no VCS
state. Resolve findings before proceeding. Done when every required draft PR exists, passes its gate and together they
meet the goal and latest Decisions. Report and delivery follow as closing steps.

## Spec compliance

### Must honor

- R-XWERQ and R-QVCRM preserve list lifetime, visibility, progress and badge counts.
- R-48MNQ and R-HTCR3 preserve stream reconnect behavior.
- R-GJ3JZ and R-Z6HX9 preserve shared status precedence.
- R-BN1BE keeps finished data outside the UI session without tasks.
- R-X7G70, R-NY7J3 and R-NQW57 preserve running transfers and separate copy behavior.
- R-TQH4R, R-EYM56 and R-KD04V distinguish reset survivors from unfinished work.
- R-WHJ9X, R-SXBM3 and R-75PZX preserve unavailable and parked surfaces.
- R-M10FN, R-EDXZZ, R-V8FA7 — retain the final path and opening outcome.
- R-1JGRX — keep both surfaces’ precedence and copy ownership.
- R-D7EJM, R-97RYH — distinguish transfer, stream and window loss.
- R-PFA82, R-1ASHS, R-6HJWY, R-TS3PM, R-1ZM6T — keep only finished data across resets.
- R-NY4Y2, R-0M22M, R-2HHWP, R-7KPFS, R-07RYQ — preserve notifying stores, event boundaries, deadlines and escaped
  values.
- R-48FS7, R-V5WP6, R-53H0K, R-HNHN8 — retain existing per-occurrence notices.
- R-S4T8H, R-B37QE, R-CZFGC — preserve card, mounting and parking behavior.
- R-0Y8GN — keep ordinary container behavior.
- R-1CA9Z, R-T2TN6, R-8MRC4, R-4K6V3, R-BEBA1, R-N05K3, R-T7BJX, R-HSMRA — use existing GUI owners and deterministic
  GPUI tests.
- R-0GZCQ — keep the actual failure and opening error visible.
- R-KJ5VF — share result behavior across equivalent controls.
- R-BN9KY — preserve the existing treatment of untrusted text.
- R-BGYHC — keep a displaced window inert.
- R-X2Z4P — leave recovery controls visible.
- R-F6GJV — preserve automatic recovery.
- R-5CS5T — handle local and remote sessions alike.
- R-X1JQC — keep session lifetime independent of the window.
- R-4EKRW — preserve reattachment when a supervisor returns.
- R-48XTJ — keep the behavior independent of harness and provider.
- R-F64VS — honor confirmed background reporting.
- R-4DGJ9 — keep dependent rules consistent.
- R-SMCM7 — use the confirmed behavior in history.
- R-STXSN — follow the product part for observable behavior.
- R-KBW56, R-SH24Q — Show the escaped final path and opening error as a saved result.
- R-ESSR9, R-2K6VH, R-8D3PZ — Keep the helm's save outcome authoritative.
- R-M97AP — Preserve existing notices.
- R-BHA03, R-N9C6S — Keep host text and deadline handling.
- R-08DR0, R-58N4A — preserve card and retry behavior.
- R-PT9X1, R-SWM7Z, R-2N7QS, R-J5DDH, R-XC6EG, R-30C28, R-XBJDM, R-B403W — preserve one reset and no inference about
  incomplete saves.
- R-R6TZG, R-AMCX3, R-6V6DF — preserve readable results, existing announcements and dismissal.
- R-WZMRH, R-67S0N, R-KB6F9 — preserve surface ownership, escaping and copy accounting.
- R-CSP8M — preserve parking, retry controls and fade deadlines.
- R-V21EK — preserve host text rendering.
- R-85PA5 — keep Downloads separate from notices.

### Must change

R-9XT34 in `CONTRACT/file-links.md` follows directly from the TODO. In the same PR pin R-9XT34 in `implements_rules` in
`crates/gui/farhelm-gui/src/session_pane/CONTRACT.md` because the pane distinguishes sidebar departure from other
parking. In the product summary replace “a failure names the file and stays until the next click or download there, or
moves to a notice when the unreachable-host card goes up” with “a failure names the file and stays until the next click
or download there, a newer failure replaces it, the unreachable-host card moves it to a notice, or the user leaves the
session in the sidebar”. Keep the existing cases. After the summary's “A result that got no notice and that the user may
have missed (cases in detail) waits in the downloads list (R-XWERQ).” and the detail's “A cancelled download leaves no
result there either.” insert “A disconnect covering a still-fading save on the shown terminal or chat leaves its final
path and any opening error in Downloads without a notice. Leaving a session in the sidebar moves undismissed download
failures there, including those on hidden tabs. A voluntary switch alone never puts a success there. A result cleared
from Downloads never goes back.” Add to detail “A disconnect here includes a stream reconnect card, the unreachable-host
card and a window reset. On sidebar departure remove those failures from the line and from any pending notices on
retained surfaces, even for a result already cleared from Downloads. Leave copy outcomes alone.”

In that PR align R-GJ3JZ in `crates/gui/farhelm-gui/src/terminal/CONTRACT.md` with this handoff. Replace “the failure
stays until the next press, download or copy” with “the failure stays until the next press, download or copy unless a
newer failure replaces it or it leaves the line under R-9XT34 or R-NY7J3”.

### Concern checks

All six root triggers are negative. This GUI change leaves helm and supervisor messages (R-3BX7G), host handshakes and
replay (R-6D400), site and feedback traffic (R-RDJKN), formats, defaults and restart durability (R-ZM4W8), running
sessions and resumed conversations across upgrades (R-QMPWJ), and installation, updates, bundle and publication
(R-C5698) unchanged. No compatibility fixture, agent CLI or terminal contract changes. No new connection, credential,
trust decision, destructive action or per-provider or per-harness branch. This changes which finished results survive a
view change or connection reset under file-links and helm-connection. The waiting list still ends at Quit.

Run `scripts/spec-for` on actual paths and affected parts before editing and follow the routed rules. Check the
resulting spec tree. At `plans/.agents/executing.md`, “Executing one plan”, step 11, run the fresh whole-stack spec
review once from the step 6 base to tip, including all shards, then the required wording review if applicable. Apply
`.agents/spec-compliance-review.md`, “Repeating a review”, to all corrections. Verified local text and spec corrections
do not restart code review, scope reassessment or unaffected runtime checks. Block at step 10 for an unlisted rule
change requiring the maintainer unless Decisions cover it.

## Release note

No release note now; ask during the release.
