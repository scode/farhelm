# Explain remote localhost links on Linux approval cards

A remote agent can ask to open a preview on a port where an unrelated program is listening on your computer. The Linux
card currently invites you to approve all local-network links from that host while you're deciding whether to open one
preview.

## Goal and settled limits

Implement “Explain remote localhost links on Linux approval cards and omit Always allow.” The maintainer settled item 21
on 2026-12-27 following Q1 in `product-council/decisions/2026-12-26-rules-terminal-and-agents-review.md` (from plan
`rules-terminal-and-agents`). No prerequisite.

For a remote session's agent request that needs approval on Linux, use the loopback set in R-RN9SB with a nonzero
effective port. Name the requesting host and port and say that opening directly reaches this computer instead. Offer
only Open and Deny. Open waits for the ordinary pause and opens the original link once through the helm without granting
continuing permission. Deny opens nothing. Keep the host setting available and honor existing local-network grants
immediately without a card. Leave ordinary Linux terminal and transcript clicks alone. Linux gets no tunnel.

## One PR

1. Run `scripts/spec-for` on the actual paths and for both product parts below. Read the required rules and relevant
   detail and history. Make both edits under Must change with the code, including the confirmation in
   `spec-lore/HISTORY.md`.
2. In `crates/gui/farhelm-gui/src/approvals/model.rs`, separate the remote port from the availability of the tunnel
   button. The helm already checks the requesting connection's host kind and classifies the URL in
   `crates/farhelm-helm/src/approvals.rs` and `crates/farhelm-helm/src/tunnels.rs`. Reuse the pending OpenUrl action's
   `tunnel_available` and the card's parsed port or HTTP(S) default. Keep a missing or false flag on the ordinary path.
   Never infer remoteness from the URL, host name or local-network category. Keep `tunnel::offer` for platform
   capability.
3. Reuse the Mac note's `HostText` and `HostSentence` path in `card.rs` for visible and accessible wording. On Linux say
   “this computer” and retain the explanation that public-link permission doesn't cover local-network links. Keep the
   site and full URL. Use the ordinary answer bar and existing Allow answer labelled Open and Deny answer labelled Deny.
   Keep Mac's Tunnel and open first with Open and Deny, its warning and consent unchanged. No new parser, protocol,
   permission, persistence or opening path.
4. Extend `model_tests.rs`'s `link_cards_offer_the_answers_their_kind_and_platform_allow`. Replace the Linux fallback
   expectation. Check the note's actual host, explicit and default ports, destination wording and separate permission,
   exact labels and answer values on both platforms, and absence of a lasting grant. Keep coverage for public, ordinary
   local-network, local-session loopback, port zero (unflagged), and preapproved Open and Dismiss. Run focused card,
   answer-pause and platform tests and check existing helm coverage for raw opening, denial and saved grants. Follow
   `AGENTS.md`, “Tests and validation”, including test authoring, recording and structural checks.
5. Remove only the named TODO in the last code PR. Under `review_feedback_queue/AGENTS.md`, “Lifecycle”, remove the
   resolved `review_feedback_queue/trailing-linux-remote-loopback-link-unwarned.md` and its index entry if still
   present. Leave the archived click decision and separate Linux tunnels TODO intact. Follow `AGENTS.md`, “Changelog
   fragments” and `releasing/EDITORIAL_GUIDANCE.md` for unsupported Linux desktop behavior. Leave docs pages and
   screenshot specs alone.

## Execution and review

First verify the nearest Git worktree or jj workspace containing the session (including a Git file) is Farhelm,
identified by root commit `a6e4045564edd1c7174d838fede7f3e9c718f2bf`. On mismatch stop before writing anything,
including the log, and report that the goal needs a Farhelm checkout. Never try an enclosing checkout. Paths are
relative to the checkout the executing session runs in.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”. After claiming, use `agent-resumeable`
on the resolved absolute path of `log.md` in the directory printed by
`cargo xtask records path plan/linux-remote-localhost-link-card` per `plans/.agents/outside-files.md`. Start fresh only
without prior work. On resume read the entire log, reconcile with actual VCS state, open PRs and the latest Decisions
(which prevail), and complete step 7's independent check.

Use `jjstack` for a small linear stack on step 6's `main@origin` or this plan's own carefully rebased open PRs only.
Keep that base through delivery. Use `plan/linux-remote-localhost-link-card/<nn>-<short-name>`. Restructure corrections
into their owning PRs including resumed work. Check the claim and push records per step 9 before every bookmark push.
Keep PRs draft, never mark ready or merge. Never edit `plans/`. Only the queue script changes state.

Explicit no-workhorse mode. Stop any active galaxy-brain. Never load, invoke or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate your work to a weaker model or lower effort. Consider bounded same-model,
same-effort help if faster without sacrificing quality, isolating writers in separate workspaces. Own integration and
every PR. Use native agents or `scode-harness-shellout` for unavailable models. Exempt the review gate, scope check and
`plans/AGENTS.md`, “Sub-agents this file requires” (resume check, Blocked and report cold reads, spec compliance, final
user-facing text review and the monitor's independent landing checks).

Before finishing each PR require one fresh-context **Opus high** reviewer with no author conversation. Give it the
runtime checkout root, range or bookmark, acceptance criteria, test-authoring checklist verbatim for test changes, a
private findings file and this charter. Check correctness, bugs, missed cases, invariants and goal compliance, design
fit and simpler alternatives, and idiomatic code. Report most severe first with file, quoted code, problem and smallest
fix. Write only findings and touch no VCS state. Resolve findings before moving on.

## Scope and unattended decisions

Before a substantial departure or another round of repeated repairs to one component, get a fresh-context review at your
own model and effort. Supply request, decisions, outline, current diff, proposed departure, need and simpler alternative
ruled out. Reuse a suitable checkpoint. Give this charter.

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
Decide in-scope forks and log each significant choice and alternatives as DECISION when made. Never ask anything in
conversation or offer extra work. Put caveats and possible follow-ups in the report. For expanded scope, weaker
guarantees or omitted requirements without an agreed fallback, continue independent authorized work then block under
step 10. Neither review nor logging grants approval. Apply scope reductions to code and checks alike.

## Resource watchdog

Immediately after resume setup and before delegating, run the installed `scode-build-goal` skill's `scripts/watchdog`
resolved with `realpath`. Follow its Resource watchdog instructions in full. Keep
`farhelm-plan-linux-remote-localhost-link-card-watchdog.json` in the executing checkout's parent, outside the record.
Log handles, delivery method, status and paths and carry running state through handoffs. Reconcile a fresh heartbeat by
stopping prior owned monitors via logged handles or verified sampler pid before starting your own. Ignore stale
callbacks.

Each session prove synthetic ALERT, killed sampler exit and STALE after two stalled intervals on throwaway files with
five-second sampling, then stop those runs. Arm observe before sample, both with `--status`, using paired maximum
30-minute Claude Code Monitors (rearm both together) or separate Codex `skillette-codex-wake-on-exit` runs with
`--exit-on-event` on observe. Acknowledge events and rearm the observer, replacing a stalled sampler after stopping it
and checking its output. Log failed verification or unavailable callbacks and use background sampling with checks, never
timer polling. Missing Deno pauses launches.

Sample every 60 seconds with a separate `--path` for checkout, home, system temporary directory, status directory and
session scratch, restarting to include new filesystems for builds or worktrees. Use default limits (disk below 5 GiB or
a quarter for volumes below 20 GiB, or below both 10% and 20 GiB, memory including cgroups below both 10% and 4 GiB).
Check after arming, before every launch and at boundaries. On shortage or monitor failure pause launches, free owned
resources or stop responsible work, restore monitoring and require a passing `check` before resuming. Log persistent
failures as blockers, retry only at natural boundaries and stop owned monitors at close.

## Done

Every required draft PR exists, passed its gate and together they satisfy the goal and latest Decisions. Step 11's stack
checks and report delivery follow as closing work, then close per step 12.

## Spec compliance

### Must change

- `CONTRACT/open-url-and-tunnels.md`, R-HEH9R. Current summary “Without the matching permission, Allow and Always allow
  open the link after the card's ordinary pause.” Use the maintainer's verbatim replacement confirmed on 2026-12-27.

  > Without the matching permission, Allow and Always allow open the link after the card's ordinary pause. On Linux,
  > when a remote session requests a loopback URL, the card instead names the remote host and port, explains that
  > opening directly reaches this computer and offers only Open and Deny. Open waits for the same pause and grants no
  > continuing permission.

  Append the scope from item 21 to that same summary line so a reader can decide the port-zero case from the summary
  alone. “This Linux exception applies only to R-RN9SB addresses with a nonzero effective port.”

  Current detail “The pause is the approval cards' (R-6DGH0).” Keep it and append “For this card, loopback means the
  addresses in R-RN9SB with a nonzero effective port. Port zero keeps the ordinary local-network card. For the Mac offer
  see R-34JY5.” This follows directly from the approved scope. Cite the updated model test alongside review. Record the
  confirmation, scope and reason in `spec-lore/HISTORY.md` under R-HEH9R per R-SMCM7.
- `CONTRACT/agent-cli-approvals.md`, R-KWAT6. Current “A card offers Allow, Always allow from the requesting host, and
  Deny, or Open and Dismiss for a preapproved web link (exceptions in detail).” Keep the summary and existing exceptions
  for direct-Allow and same-host cards. There is no remote link exception in that list. Append “For a remote session's
  loopback link with a nonzero effective port requiring approval, Linux offers Open and Deny (R-HEH9R). The Mac offers
  Tunnel and open first, then Open and Deny (R-34JY5).” This alignment follows directly from the decision and existing
  Mac behavior.

### Must honor

- R-SMCM7, R-4DGJ9, R-F64VS. Record confirmation and keep both parts consistent with it.
- R-KT45S, R-BN9KY, R-569FE, R-KJ5VF, R-TFNPP, R-YB868, R-FCT4G. Keep authority tied to the requesting connection,
  including environment hosts. Use the same approval operation.
- R-07KG1, R-C3KTG, R-T2TN6, R-RQX27. Keep the GUI on the existing channel and test both injected platform offers.
- R-RN9SB, R-34JY5, R-Q7TQ3, R-MDZQ8, R-6D9A7, R-47Y29. Keep address scope, Mac tunnels and click behavior separate.
- R-FHWR1, R-X8BGV, R-70868, R-QMB3S, R-SFYZQ, R-J5RH7, R-1CB8C, R-JH9EB, R-9GCE9. Preserve category grants and
  disclosure.
- R-V3N05, R-CQK03, R-QPRBB, R-6D18Q, R-WD0ER, R-3WMPV, R-23SV0, R-98CDX, R-PHHHK, R-9MT3V, R-TRH3Z, R-QR62Q. Keep raw
  opening through the helm, refusal outcomes and preapproved test cards without a native opener.
- R-6DGH0, R-4VRJV, R-YT23K, R-ZT5HP, R-ZGZWJ, R-P3E9Z. Preserve reachable answers, the 700 ms pause, rearming on
  movement and double-click protection.
- R-FAE6X, R-V4DS0, R-5Q2Z8, R-NXJE0, R-B9RH8. Show complete labelled data and answer by approval ID.
- R-07RYQ, R-R6TZG, R-7KPFS, R-BHA03, R-V21EK, R-N9C6S, R-4J7VJ, R-NJES0. Escape and isolate host text, expose the
  warning to assistive technology and keep button help and roles.
- R-ZZPTT. Linux desktop remains build-only.

### Concern checks

No wire or fixture change (R-3BX7G), running host or replay change (R-6D400), site or feedback request (R-RDJKN), stored
format, default or restart change (R-ZM4W8), old session incompatibility (R-QMPWJ), installation, bundle, update or
release layout change (R-C5698). No CLI or agent terminal change, new connection, credential flow, destructive action or
harness/provider branch. Yes for trust decisions. The Linux card loses a standing-grant choice under
`CONTRACT/open-url-and-tunnels.md` and `CONTRACT/agent-cli-approvals.md`. Keep `CONTRACT/security.md` host-text
protections. Existing permissions retain their meaning.

Run step 11 of `plans/.agents/executing.md` once for the whole stack from step 6's base to tip, then the holistic
user-facing text review. Apply `.agents/spec-compliance-review.md`, “Repeating a review”. Verified local text and spec
corrections do not restart ordinary code review, scope reassessment or unaffected runtime checks. Block under step 10
for any unlisted change requiring maintainer approval unless Decisions cover it.

## Release note

No release note now; ask during the release.
