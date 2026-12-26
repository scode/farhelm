# Keep lost terminal input visible across reconnects

A terminal can reconnect in half a second. The user still needs to know to check a command before sending it again.
Implement the maintainer's adopted recommendation 1 in
`product-council/decisions/2026-12-26-hosts-reconnect-with-reasons-review.md` and the following request from `TODO.md`,
"Plan follow-ups".

- **Keep lost terminal input visible across reconnects.** A reconnect can take the warning away in half a second
  (R-48MNQ, R-NVPBC, `review_feedback_queue/undelivered-input-never-reported.md`).
  - Show the disconnect reason while disconnected. Reserve “Last attempt failed” for an actual failed retry. If typing
    or a paste may have been lost, keep a dismissible warning on the session across retries and after reconnect. Never
    resend uncertain input automatically. Leave dead-network detection separate.
  - Refuse pastes over 8 MiB in the app before sending anything. Give the limit and suggest uploading a file (R-VE2JB).

  From plan `hosts-reconnect-with-reasons`.

Wait for `chat-reconnect-and-reload-warnings.md` to land. Build on its changes to the shared reconnect card and retry
timing. Preserve its disabled and scheduled actions and focus behavior. Leave permanent refusal policy, missing hosts
and silent network detection to their own work.

## Work and evidence

### 1. Refuse oversized terminal pastes locally

In `crates/gui/farhelm-gui/src/terminal/attached.rs`, check the UTF-8 byte length of ordinary clipboard text in
`AttachedTerminal::pasted` after classifying the paste but before `pasted_text` or the first group. Cover the shortcut,
menu and platform paste paths. Above 8 MiB, use the existing refusal display (reuse the line replacement in
`terminal/attachments.rs` without inventing an unready state) to explain that nothing was sent, name the limit and
suggest Paste via file upload. Never switch to upload automatically or disconnect the terminal. Keep file, image,
explicit upload, directly integrated chat, typing and dictation paths intact. Amend R-DMFXM here.

Test multibyte text immediately below, at and above the limit, including text that filtering or newline normalization
would shrink. Assert zero groups on refusal, the visible remedy and an intact attachment. At exactly 8 MiB the app
permits the paste. The supervisor still limits encoded and queued bytes independently. Bracketed paste markers or
earlier input can exhaust that budget. Exercise that distinction without loosening either limit. Narrow
`review_feedback_queue/undelivered-input-never-reported.md` for the local fix.

### 2. Separate the reason for reconnecting from the warning to check input

- Give `DetachCode::InputFailed` the spelling `input_failed` in `crates/farhelm-proto/src/lib.rs`. Advance
  `PROTOCOL_VERSION` to the next available value with its pins, both ends and the new spelling test together. Check
  every match and fixture. Leave the grid format and permanent terminal-host protocol alone.
- In `crates/farhelm-supervisor/src/service/connection.rs`, cover both synchronous grid input rejection and
  `ForwarderEnd::InputFailed` via `detach_naturally`. Preserve the distinction in `grid_stream.rs` between known
  rejection, backlog and missing confirmation. Keep the ownership and stale detach checks, cancellation, teardown and
  deletion guards. End only the affected attachment. Carry the code and safe reason through
  `crates/farhelm-helm/src/terminal.rs`. Never infer failure from prose, echo input or replay it.
- Cover the helm's own oversized grid frame rejection in `crates/farhelm-helm/src/client.rs` and its terminal WebSocket
  test. Use the attachment's stream kind for the shared send path. Give an oversized grid frame `input_failed`, end that
  attachment and forward neither the rejected frame nor later input on it. Preserve direct-agent `other` and the initial
  shell refusal's separate `tab_unavailable` marker on `other`. Test both alongside the code spelling, including a 64
  KiB plus one frame. Update nearby stale comments about takeover or `other`.
- In `crates/farhelm-helm-client/src/terminal.rs`, retain automatic reattachment. Pass the reason and its origin through
  the existing reconnect events to shared GUI recovery and `terminal/chrome.rs`. Distinguish the end of a live stream,
  an initial refusal and a failed retry. Display the supplied reason while disconnected. Only a failed retry may say
  “Last attempt failed”. Replace or clear the reason when the next attempt ends. Avoid implying network loss when the
  program stopped reading. Preserve special cards, waits and stops. Update fakes and direct-agent consumers together.
  Apply shared card behavior to chat. Only terminals, including a chat session's shell tabs, get terminal warnings.
  Update the post-attach no-reason expectation in `crates/farhelm-helm-client/src/terminal/tests.rs` and corresponding
  chat coverage. Treat blank reasons as absent.
- Independently retain a dismissible, non-red session notice for reported terminal input failures. Use the session
  pane's conditional notices between the top row and terminal. Explain what failed or might be missing and ask the user
  to check before sending again. Identify the affected terminal when several exist. Never guess which characters
  arrived. Capture the event even when the card never paints. Keep it through failed retries, successful reconnect, tab
  switches and leaving and returning to a session in the same window, including eviction of its terminal view. Use the
  full host entry and session identity. Prefer the existing `PerSession` pattern in `terminal/tunnels.rs` with the
  latest warning per terminal. This avoids carrying upload-specific promotion and clearing behavior into input warnings.
  Hold notices during host outages and pending Delete. Restart and Suspend hold the reconnect card alone. Preserve
  accessibility and focus. A dismissal affects only the warning seen. Later failures must surface again. Prune on proven
  session removal or UI session reset. Reuse `listing_proves_gone` and its existing evidence. Under R-269TH a successful
  filtered reply omitting the open session after the helm answered the query naming it proves removal unless its host's
  list was cut before reaching it. Filtering alone proves nothing for hidden sessions. Preserve successful Delete and
  Replace evidence. Failed reads, tab closure and eviction do not prove removal. Test this without keeping terminals
  attached. No disk state, extra acknowledgements, dead-link detector or warning on an ordinary drop without evidence of
  input failure.
- Test both supervisor paths including overflow, partial paste and lost confirmation, a stale attachment, and the relay.
  Pin retry decisions for both codecs. Drive the client and GUI through a live cut, first refusal, actual retry failure
  with and without reason, and a fast success. Verify the warning survives independently, stays scoped when sessions
  share names, and can be dismissed without dismissing a subsequent failure. Assert no replay and no warning for an
  unrelated drop or chat. Use controlled time and existing fixtures.
- Make the remaining spec changes below in this PR. Close `review_feedback_queue/undelivered-input-never-reported.md`
  for the reported failures and paste cap, retaining any distinct unresolved work per `review_feedback_queue/AGENTS.md`.
  Narrow `review_feedback_queue/reconnect-card-hides-host-refusal-reason.md` to the remaining lasting-refusal issues.
  Leave silent-link feedback alone. Remove the entire covered TODO entry in this last code PR.

Follow `AGENTS.md`, "Tests and validation", including focused runtime evidence, spec checks and relevant GUI goldens.
Keep test references, module claims, rule history and website contract mappings accurate in each owning PR. Read the
governing files before touching those paths. Never touch the live install.

## Execution

First verify that the nearest Git worktree or jj workspace containing the session's working directory belongs to
`scode/farhelm` (a Git file counts). On mismatch stop before writing anything, including the log, without trying an
enclosing checkout. Report the need to start in a Farhelm checkout. Resolve project paths from the checkout the
executing session runs in. After claim, immediately find the record with
`cargo xtask records path plan/terminal-lost-input-warnings` per `plans/.agents/outside-files.md`, "Files outside the
repository". Invoke `agent-resumeable` on its resolved absolute `log.md` path. Read any existing log and reconcile it
with repository state and open PRs before resuming. Start fresh only if absent.

Immediately after resume and before delegating, resolve the installed `scode-build-goal` skill's `scripts/watchdog` with
`realpath`. Follow its "Resource watchdog" instructions throughout, including verification, observation, sampling,
checks, recovery, fallback, handoff and shutdown. Keep `farhelm-plan-terminal-lost-input-warnings-watchdog.json` in the
executing checkout's parent directory. Watch the checkout, home, system temporary directory, status directory, scratch
and any additional worktree or build filesystem every 60 seconds at default thresholds. Verify on throwaway status files
at five seconds with synthetic alert, sampler death and stale heartbeat. Arm the observer first and then sampler through
the harness mechanisms. If unavailable or verification fails log the fallback and run the background sampler with
explicit checks. Check before every workload launch and at boundaries. Pause launches on shortage or monitor failure
until owned resources are freed or monitoring restored and the check passes. Missing Deno or persistent failure blocks
launches. Record handles, paths and delivery method, reconcile old monitors on resume and stop only your own monitors at
completion.

Use no-workhorse mode. Stop any active galaxy-brain workflow. Never invoke, load or follow `scode-galaxy-brain` or
`scode-model-routing`. Never delegate implementation to a weaker model or lower effort. Same-model, same-effort help is
optional for bounded work when it saves time without compromising quality. Isolate conflicting work in separate
worktrees or jj workspaces and integrate it yourself. Use `scode-harness-shellout` for non-native models. The named PR
review and the checks in `plans/AGENTS.md`, "Sub-agents this file requires", are exempt from delegation restrictions.
These include the resume check, blocked-question and report cold reads, spec-compliance review and applicable
user-facing text review.

Follow `plans/.agents/executing.md`, "Executing one plan". Use `jjstack` for a small linear stack from `main@origin` or
this plan's own resumed PRs only, with bookmarks `plan/terminal-lost-input-warnings/<nn>-<short-name>`. Restructure
corrections into the owning PR, including resumed work. Open drafts only. Never mark ready or merge. Follow `AGENTS.md`,
"Conventional Commits" and "Changelog fragments". Never edit `plans/`, `website/src/content/docs/` or
`scripts/docs-shots/`.

Before finishing each PR require one fresh-context **opus high** reviewer. Supply the checkout root, range or bookmark,
acceptance criteria, applicable test-authoring checklist verbatim, private findings path and this charter. Review
correctness, bugs, unhandled cases, invariants and acceptance criteria, design fit and simpler options, and idiomatic
use of each language. Write findings to the named file in severity order, giving file, quoted code, issue and smallest
fix. Edit nothing else and leave VCS state untouched. Address findings before continuing.

### Reassess departures

Before a substantial departure or another repair round after repeated corrective reviews, reassess necessity at an
existing checkpoint where possible. Use a fresh reviewer at your model and effort. Supply the original request,
decisions, outline, current diff, constraints, relevant code, proposed change, reason, simpler alternative ruled out and
private findings path with this charter.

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

Delegates leave unapproved mechanisms unbuilt and report dependencies, checks and unfinished work at handoff. Decide
routine choices within scope, including close reuse calls after reassessment. Log major choices and alternatives as
DECISION. Remove unnecessary machinery while keeping agreed behavior. Follow `plans/AGENTS.md`, "Unattended means no
questions". Never ask anything in conversation, even optional questions or offers. For material expansion, a weakened
guarantee or omitted requirement without an agreed fallback, block per `plans/.agents/executing.md`, "Executing one
plan", and continue independent work where possible. Put follow-ups in the report. Neither a log nor a review grants
authority.

The goal is complete when the open draft stack meets the acceptance criteria and latest `## Decisions` entry if present
and every PR has passed review. Deliver the report as the closing step.

## Spec compliance

### Must honor

- R-Y07XH, R-PKF9T, R-6DMQT, R-48XTJ, R-7NVTN, R-YNDD0 — Preserve accepted work, connection ownership, dispatch
  boundaries, coordination and diagnostics.
- R-Y06B7, R-D81RN, R-569FE, R-S4PS3, R-VVQ91, R-7RVP9, R-X654M — Preserve authority, isolation, seat ownership and
  network boundaries.
- R-0V1J5, R-SC433, R-A265B, R-1ARWD, R-0FJN8, R-PG6P2, R-T8BX6, R-YRG4X — Retain multiplexing, frame isolation,
  nonblocking routing, writer allowances and stall handling.
- R-58HTW, R-RMEXQ, R-Y967T, R-01V2W, R-6E396 — Keep retirement, outstanding mutations and heartbeats independent of the
  warning.
- R-D97SY, R-H3RQE, R-XTWEW — Keep restricted command diagnostics out of session errors.
- R-PT9X1, R-ZXD2P, R-JM7BE, R-7P4ZT, R-2K9Y4, R-MXQDN, R-TM18F, R-E8PAW — Respect UI reset, removal evidence, qualified
  GUI keys and bare supervisor identifiers.
- R-Q43TG, R-0404Z, R-4EN7D, R-JXX48, R-VDBMV, R-57NB0, R-X6EM7 — Preserve attention, suspension, recovery, host routing
  and permanent host compatibility.
- R-XWXS5 — Retain the standard help for controls.

- R-STXSN, R-765KA — Preserve product authority and explicit exceptions.
- R-N4AZ5, R-FA3JX, R-4RN86, R-X38E6, R-GC6C3, R-GFD8X, R-EPJJZ — Keep output flow control, replay, isolation, input
  epochs, host recovery, heartbeat and writer independence.
- R-Q3Z6C, R-3FK26, R-DYVZK — Preserve upload actions and lifetime, clipboard ordering and failed-read behavior.
- R-5NHH8, R-S0XCJ, R-QTNR6, R-W4PPP, R-VE9DD — Preserve dismissal scope, accessibility, focus and real layout
  verification.
- R-TVR0D, R-40VYY, R-7Q1B1, R-0Y8GN, R-27AG8, R-BNSTJ, R-G4KWT — Keep chat recovery, container terminals, retired cards
  and tunnel failure lifetimes independent.

- R-SMCM7, R-F64VS, R-4DGJ9 — Record the actual confirmations and reconcile dependent contracts.
- R-Y8JWQ — Choose the wire design on its merits and bump the protocol.
- R-R73TB, R-KT45S — Make the input failure a typed, host-scoped fact.
- R-S6GA7 — Preserve server ownership of accepted work.
- R-0GZCQ, R-KJ5VF — Give actionable errors consistently across paste entry points.
- R-BN9KY, R-CZJE4, R-2N1JJ — Keep host text untrusted and failures isolated.
- R-GQR9N, R-X0VQ2 — Preserve one UI seat and diagnostics.
- R-AF6SM, R-KMQPJ, R-GHG95, R-BHMV9, R-62WE3 — Require a compatible protocol before transfer.
- R-5MTN3, R-C8037 — Keep shared types and qualified session identity.
- R-069ZK, R-1RGP7 — Keep frame bounds, pause/resume and direct-agent refusal behavior.
- R-2VD3M — Keep the unavailable-tab Boolean separate from the code.
- R-59V36 — Keep terminal streams separate from the UI channel.
- R-HJEGZ, R-D8EV6, R-VMZVR, R-HXE7S — Preserve stream selection, grid format and stall timeout.
- R-7KWMV, R-HCKBW — Preserve direct-agent bounds, refusals and automatic recovery.
- R-3SF5E, R-QRXHP — Preserve handshake order and attachment ownership across overlapping connections.
- R-FV73M, R-25WX5, R-CR6XP, R-JK0YV, R-GMX29 — Preserve whole-paste handoff, bounded input, failure while paused and
  cancellation.
- R-YP71A, R-M37BD, R-MHG07 — Keep attach refusals, catch-up and terminal exit distinct.
- R-0XTY9, R-PXT0D, R-AYC5X — Never resend uncertain input or write across a lost-input epoch.
- R-VE2JB, R-9GHMZ — Preserve the independent 8 MiB runtime and per-terminal budgets.
- R-6BWN3, R-69EG5 — Preserve Delete's notice priority and accepted failed-Delete outcomes.
- R-N72GW, R-J75PP — Preserve takeover and restart attachment behavior.
- R-SQ4MM, R-76E2N — Preserve submission classification and ordinary attached typing.
- R-H9Y9G, R-F6GJV, R-QX3VH, R-X2Z4P, R-13JEK — Preserve health checks, recovery regimes and protocol-fault stops.
- R-CQ5K5, R-A2QJ0, R-S1K6J, R-4KZ61, R-PG5C8, R-BGYHC — Preserve single-viewer and seat behavior.
- R-X59H1, R-7VNHE, R-QT6HH, R-25MYT — Preserve output stalls, explicit recovery and isolation.
- R-6F2BJ, R-7BF1B, R-CAP7W — Preserve terminal replay and viewability.
- R-0776A, R-7H7DZ, R-HECB1, R-JS9B1, R-5V0X2 — Preserve exact-version interoperability and actionable incompatibility.
- R-5519D, R-4EKRW, R-T1RQ1, R-5CS5T — Preserve session durability and local/remote parity.
- R-R9RPJ, R-AHFM9 — Keep terminal activity independent of management work.
- R-KAMR0, R-3N5WK — Preserve the meaning of sent user input and blocked status.
- R-FVDZW, R-7GGBZ — Keep the warning on the session.
- R-A2BX8 — Keep every running-session compatibility surface unchanged.
- R-C3KTG, R-07KG1, R-8F135, R-TPVZ8 — Preserve crate boundaries and wire compatibility coverage.
- R-0BN45, R-RSRBF — Preserve attachment ownership and output replay.
- R-08DR0, R-WHJ9X, R-58N4A, R-S4T8H — Preserve unavailable and recovery cards, inert terminals and host-return
  behavior.
- R-269TH, R-G9MQX, R-H7K1G — Clear warnings on proven session removal. Honor the named open-session exception even
  under a filter. Filtering out a hidden session and closing a tab prove no session removal.
- R-PKGSY, R-HD5JQ — Use conditional pane notices and preserve steady-state terminal geometry and keyboard order.
- R-ZT4FW, R-E2PP7, R-254X4 — Classify first. Keep explicit uploads exact and uncapped.
- R-FSQB0, R-EDBS2, R-QGTVP, R-6YTCT — Preserve upload delivery, accessible refusals, strip controls and carried
  attachment outcomes.
- R-4YZ96, R-5W6NH — Preserve clipboard responsiveness and existing late-paste behavior.
- R-APDH7, R-GTBE3, R-NBRS5 — Keep network ownership in the client, streams independent and input confined to its
  intended attachment.
- R-FCWQN, R-MSPRF, R-6TMK4, R-5JX22 — Preserve retry and stop policy, protocol-fault handling and catch-up bounds as
  amended by the predecessor.
- R-HTCR3, R-2N7QS, R-TQH4R, R-KD04V — Distinguish stream recovery from a full UI reset. Add no new reset survivor.
- R-G9KB0, R-YT23K — A dismissal acts on the warning presented.
- R-GB343, R-48NJ4 — Chat uses the shared reconnect policy. Its shell tabs retain ordinary terminal behavior.
- R-W8CDF, R-X6VMT, R-A84PB, R-Z88Y9 — Preserve tab survival, silent exit, closed-tab behavior and unavailable-tab
  fallback.
- R-WZMRH, R-MGAHC, R-QN2WF — Preserve stream model ownership and bounded fault restarts.
- R-75PZX, R-0Y33Y, R-11XY6 — Preserve pane ownership, mounting and interaction signaling.
- R-PFA82, R-J76YW, R-30C28, R-XBJDM, R-3WZXD — Keep warnings local to their UI session, respect displacement, and look
  up the full session key independently of the displayed list.
- R-48FS7, R-M97AP — Keep the warning in the pane and preserve window notice ownership and styles.
- R-07RYQ, R-7KPFS, R-BHA03, R-V21EK, R-N9C6S — Escape and isolate host text, including accessible names.
- R-R6TZG, R-AMCX3, R-1AA63, R-GF2M4, R-RVVD7, R-Y35VV, R-J71VR — Expose warning and control state, preserve focus and
  terminal keys, and keep repeated reconnect updates quiet.
- R-4J7VJ, R-NJES0, R-ZXHK1, R-CEG08 — Use standard labelled and themed controls with help and single activation.
- R-T2TN6, R-4K6V3, R-8MRC4, R-S6WTM, R-G645K — Preserve deterministic GUI verification and runtime restrictions.
- R-N05K3, R-HSMRA, R-T7BJX, R-6A4K7, R-SAMRN — Use seeded scheduling, controlled time, presented frames, event-driven
  redraw and stable domain identities.
- R-ZW3YM — preserve existing cards, inert terminals, notice position and steady-state layout.
- R-5H8MK, R-7HFD2, R-SXBM3, R-CZFGC — preserve tab selection and view retention independently of warning lifetime.
- R-K1MAG, R-DR3QM, R-F9MX6, R-GWJA3 — shell tabs remain terminals, survive reconnect and retain silent closure and
  focus behavior.
- R-QFYPG, R-R9QBW, R-M6373 — preserve ownership, replay, takeover, restart, Delete precedence and refusal distinctions.
- R-4DZA6, R-9Z1BY, R-G31KT — keep relay limits, flow control and stream kinds intact.
- R-A70GF, R-67S0N — retain direct-agent prompt recovery, refusal and host-text behavior.
- R-PGWZB, R-6KW0W, R-MV5XQ, R-5VAXZ, R-ZQQ17, R-80P3Q, R-61HN9 — preserve paste classification, explicit file upload,
  transfer independence and accessible refusal presentation.
- R-B403W — retain UI reset and displacement boundaries without command reconciliation.
- R-35JH4 — use existing conditional notice styling and preserve notice ownership.
- R-XBPQ5, R-8GH0R, R-57V6P, R-895Y0 — dismissal and late events respect the focus coordinator and existing traps.
- R-G77EW, R-E29QB — Preserve raw terminal input and existing health checks.
- R-4J40Y, R-CTQCG — Distinguish proven removal from absence in a filtered or capped listing.
- R-N619G — Preserve stream types, framing, stall semantics and direct-agent backlog handling.
- R-66XZH, R-906SP, R-F9ZKP — Leave permanent host surfaces unchanged.
- R-ZE9PQ — Preserve chat recovery and prompt settlement independently of shell-tab input failures.
- R-XC6EG, R-H800G, R-0M22M — Keep warnings local to the correct UI session and session key, independent of the terminal
  view, with ordinary reset and displacement behavior.
- R-C6Q1P — Preserve focus ownership, late-result behavior and focus after dismissal.
- R-85V5V — Refuse disconnected-host operations without queueing them.
- R-9J13N — Resolve session operations by full entry-bound identity.
- R-YAEY1 — Failed or partial projections cannot establish deletion.
- R-EZEH0 — Preserve cancellable WebSocket lifetimes.
- R-MBRDM — Keep supervisor failure separate from UI channel failure.
- R-JDYE1 — Preserve CLI and agent idempotency.
- R-V4HZN — Keep detach reports on the existing attachment channel.
- R-M1NZM — Preserve the bounded bulk allowance ahead of typing.
- R-X79PX — Retain existing blocked-mark clearing evidence.
- R-7MAKJ — Keep ordinary pane interaction distinct from a session switch.
- R-VQKYV — Use the full canonical session reference.
- R-CD77R — Bind warnings to the original host entry.
- R-B37QE — Keep identical bare session IDs on different entries separate.
- R-KNJ10 — A re-added host has a fresh entry identity.
- R-QMF7T — Keep detach meaning independent of transport and provider.
- R-HHDYN — Contain host effects to their authorized scope.
- R-9AFPY — Keep SSH answer-bearing diagnostics out of logs, persistence and agent replies.
- R-FNM4N — Preserve the separate host failure diagnostic lifetime.
- R-HJNNB — Preserve host retry and re-probe behavior.
- R-MYHGM — Keep unreachable sessions available from cached state.
- R-8XZ82 — Preserve existing attention evidence during the alert grace period.
- R-46MDH — Count attention only for the relevant session.
- R-AM9XZ — Preserve sandbox activity and idle accounting.
- R-N6RSX — Preserve the suspended-session card.
- R-HE14H — Preserve controls available while suspended.
- R-4TF9J — Never resume a suspended sandbox automatically.
- R-655AB — Preserve automatic suspension for both sandbox kinds.
- R-JGN2F — Preserve re-probing without initiating Resume.
- R-PMH0P — Preserve approval placement below session tabs.
- R-J2DEK — Preserve the approval region’s size and reachable controls.
- R-AVDHZ — Preserve the short-viewport approval fallback.
- R-WSGMQ — Preserve keyboard and ordinary UI usability while approvals wait.
- R-SRMYE — Preserve actionable protocol-skew diagnostics.
- R-K532M — Keep running sessions usable across updates.

Keep the permanent host's input and change policy in `crates/terminal-host/SPEC.md` intact.

### Must change

All five edits follow directly from the adopted recommendation. No separate wording or wire spelling was confirmed.
Amend R-DMFXM in PR 1 and the other four in PR 2, keeping the predecessor's qualifiers. In each PR record the relevant
part of the adopted decision in `spec-lore/HISTORY.md` under R-SMCM7. Cite the council record and the product rule.
Preserve the rationale for typed codes in protocol history. The reconnect card can vanish before it paints and replaying
a command can run it twice.

In PR 2 add R-48MNQ to `implements_rules` in `crates/farhelm-supervisor/src/service/CONTRACT.md` and
`crates/farhelm-supervisor/src/grid/CONTRACT.md`. In `crates/farhelm-helm/src/client/CONTRACT.md` retain R-632BV and add
R-48MNQ, R-H9Y9G, R-X59H1 and R-7VNHE. The supervisor reports grid input failures. The helm’s supervisor client also
originates input failures and controls output pause and stall detachment. Retain the existing product mappings in
`website/CONTRACT.md`.

#### Protocol

**R-PSX9S, `crates/farhelm-proto/CONTRACT.md`**

**Current**

> Every terminal detach carries a DetachCode (taken_over, stalled, tab_closed, replaced, other) beside free-text reason
> (both forwarded in the helm's detached notice), and a non-displacing attach refused for another holder returns
> `ErrorKind::TakenOver` rather than a message-matched `Conflict`.

**Proposed**

> Every terminal detach carries a DetachCode (`taken_over`, `stalled`, `tab_closed`, `replaced`, `input_failed`,
> `other`) beside its free-text reason. A reported grid input failure uses `input_failed`, including when delivery is
> uncertain. The helm forwards both code and reason in its detached notice. A non-displacing attach refused because
> another client holds the terminal returns `ErrorKind::TakenOver` rather than a message-matched `Conflict`.

**Detail addition**

> The reason is for display. A viewer recognizes a reported grid input failure by its code, even when the reason
> changes. An unavailable shell tab's initial refusal still uses `other` with the separate marker in R-2VD3M.

#### R-DMFXM — `CONTRACT/attachments.md`

**Current**

> Pasted plain text passes through as ordinary terminal input without ASCII control characters (tabs and line breaks
> stay), or into a directly integrated agent's prompt editor (Paste via file upload intercepts it: R-E2PP7).

**Proposed summary**

> The app refuses an ordinary terminal text paste over 8 MiB of original UTF-8 before sending any of it, names the limit
> and suggests Paste via file upload. Otherwise the text goes through as terminal input without ASCII control characters
> (tabs and line breaks stay), subject to the separate input budget. A directly integrated agent's prompt editor takes
> pasted text as before. Paste via file upload intercepts text in either case (R-E2PP7).

**Detail addition**

> Measure the clipboard text before filtering control characters, normalizing line endings or adding bracketed-paste
> markers. Exactly 8 MiB passes this check. The terminal can still refuse input when the encoded bytes and earlier input
> waiting for delivery exceed its budget. The app never uploads a refused paste automatically.

Keep the existing paragraph about ASCII controls, C1 and typed keys. The existing 2026-12-24 and 2026-12-08 history
entries remain true.

#### R-NVPBC — `crates/farhelm-helm-client/CONTRACT.md`

**Current**

> The desktop app reattaches after a `replaced`, `taken_over` or `other` detach (a `tab_unavailable` one waits for
> Reconnect: R-2VD3M) and stops on a stall or a closed tab, on terminal and direct-agent streams alike.

**Proposed summary**

> The desktop app reattaches after a `replaced`, `taken_over`, `input_failed` or `other` detach, except that an `other`
> marked `tab_unavailable` waits for Reconnect (R-2VD3M). It stops on a stall or a closed tab. Both stream codecs follow
> the same policy.

Keep the existing detail about the codec-independent policy. The 2026-12-11 history correction explicitly preserves the
marked `other` exception.

#### R-GRV1B — `crates/farhelm-helm-client/CONTRACT.md`

**Current**

> The reconnect card is told each wait and attempt: attempt number, the six retries it counts against, the phase
> (retrying or probing), the next delay, and the reason if the last attempt was refused with one.

**Proposed summary and corresponding detail**

> The stream reports every wait and attempt to the terminal or chat reconnect card, with the attempt number, six-retry
> count, retry or probe phase and next delay. It distinguishes a live disconnect, an initial refusal and a failed retry
> and passes on any supplied reason. Each ended attempt replaces or clears that reason. A terminal input failure reaches
> the caller independently of the changing card reason.

Keep the existing R-X2Z4P reference. The event must reach the caller even when no wait is painted.

#### R-48MNQ — `CONTRACT/session-view.md`

**Current**

> A dropped terminal stream between window and helm shows the same card with `Session unavailable — reconnecting`, the
> reason if the last attempt was refused with one, and Reconnect now, not a red banner (exceptions in detail).

The current detail says “When the last attempt was refused with a reason, whether the host or the helm gave it, the card
also shows that reason while the retries go on. The next attempt's result replaces or removes it.”

**Proposed summary**

> A dropped terminal or chat stream shows the same calm `Session unavailable — reconnecting` card with the supplied
> disconnect or refusal reason and a neutral Reconnect now button, without a red detach banner (exceptions in detail).
> Reconnect now is shown unavailable after a brief delay during an attempt and available during scheduled waits. Only a
> failed retry gets “Last attempt failed”. A reported terminal input failure leaves a separate, dismissible, non-red
> warning identifying the affected terminal when needed and asking the user to check before sending again. It survives
> retries, reconnects, tab and session switches and view eviction until dismissed, the session is removed or the UI
> session ends. Dismiss only the warning shown. Never resend uncertain input automatically.

**Replace the current reason sentences in detail**

> While disconnected, show the supplied reason for the live disconnect or refusal, whether it came from the host or the
> helm. Only a failed retry gets “Last attempt failed”. The next attempt's result replaces or removes the reason.
>
> A reported terminal input failure leaves a warning on its session even if the reconnect card never appeared. Say what
> failed or may be missing and ask the user to check before sending again. Name the affected terminal when the session
> has several. A later failure remains visible even if the user dismisses an earlier one. Keep the warning until
> dismissed, the session is removed or the UI session ends. A dropped stream alone gives no evidence that input failed.
> Never resend uncertain input automatically.

Keep the existing neutral button, no-red-detach-banner rule, exceptions, and the predecessor plan’s full button
paragraph. Its explicit unavailable and scheduled states apply to both terminal and chat.

### Concerns

- R-3BX7G applies. Check the protocol, grid, direct-agent and launch contracts, shared agent credentials and relay,
  durability and upgrades, helm sessions and GUI direct-agent rules. The supervisor, helm, client, fakes and tests move
  together with exact version matching. No compatibility shim or grid snapshot change. R-6D400 and R-QMPWJ do not apply
  to the transient detach. No old host frame, adoption, replay or running-session requirement changes.
- R-ZM4W8 has no storage, default, persistence or restart change. R-RDJKN and R-C5698 have no release-site, updater,
  installer or Mac layout change. No CLI or custom-agent teaching changes. A program sees no bytes from an oversized
  local paste. Other accepted input semantics stay intact.
- No new outbound connection, credential, trust, approval, destructive action, harness or provider branch, startup sweep
  or interprocess lock. Check the affected session-view, terminal-core, terminal-tabs and attachments routes, shared
  consumers and docs mappings. Keep comments scoped to implementation and rule references.

Run the whole-stack spec review once per `plans/.agents/executing.md`, "Executing one plan", step 11 and follow
`.agents/spec-compliance-review.md`, "Repeating a review". An unlisted rule change needing the maintainer blocks.
Verified local text and spec corrections do not restart ordinary review, scope reassessment or unaffected runtime
checks. Complete the final wording review per step 11 with Gemini 4 Neon high via Antigravity.

## Release note

No release note now; ask during the release.
