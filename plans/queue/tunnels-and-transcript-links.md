# Fix direct-agent link parity and tunnel error, overlay, hover, and consent handling

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `tunnels-and-transcript-links`
- Dependencies: runs after `plans/queue/reply-file-path-links.md` (do not start until every listed plan has landed and
  left `plans/queue/INDEX.md`).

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

1. PR 01 (`plan/tunnels-and-transcript-links/01-direct-agent-link-detection`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-direct-agent-link-detection-and-disclosure-bugs.md`
   (`review_feedback_queue/trailing-direct-agent-link-detection-and-disclosure-bugs.md`)
2. PR 02 (`plan/tunnels-and-transcript-links/02-tunnel-failure-unmounted`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-tunnel-failure-unmounted.md` (`review_feedback_queue/trailing-tunnel-failure-unmounted.md`)
3. PR 03 (`plan/tunnels-and-transcript-links/03-tunnel-approval-failure`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-tunnel-approval-failure.md` (`review_feedback_queue/trailing-tunnel-approval-failure.md`)
4. PR 04 (`plan/tunnels-and-transcript-links/04-tunnel-gesture-summary`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-tunnel-gesture-summary.md` (`review_feedback_queue/trailing-tunnel-gesture-summary.md`)
5. PR 05 (`plan/tunnels-and-transcript-links/05-tunnel-overlay`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-tunnel-overlay.md` (`review_feedback_queue/trailing-tunnel-overlay.md`)
6. PR 06 (`plan/tunnels-and-transcript-links/06-close-busy`): `TRIAGE_OUTCOMES.md` heading `## trailing-close-busy.md`
   (`review_feedback_queue/trailing-close-busy.md`)
7. PR 07 (`plan/tunnels-and-transcript-links/07-tunnel-stale-alias`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-tunnel-stale-alias.md` (`review_feedback_queue/trailing-tunnel-stale-alias.md`)
8. PR 08 (`plan/tunnels-and-transcript-links/08-repeated-hover`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-repeated-hover.md` (`review_feedback_queue/trailing-repeated-hover.md`)
9. PR 09 (`plan/tunnels-and-transcript-links/09-tunnel-consent-save`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-tunnel-consent-save.md` (`review_feedback_queue/trailing-tunnel-consent-save.md`)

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
- **Approved product-rule and approval-gated rule edits:** Maintainer approved all 6 proposed rule edit(s) recorded in
  `## Spec compliance` verbatim as shown on the planning questions page.

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-direct-agent-link-detection-and-disclosure-bugs.md`

- Outcome: `fix spec+code`.
- Assessment: Bundled 5-sub-item finding (plus 3 overlapping follow-ups through f677bd92); verified against main
  (04a8d5a6): 4 of 5 sub-items fully confirmed, 1 sub-item partly confirmed (earlier narrowing on open-display hint
  refresh remains fixed). (1) Long-line scanning (`g19/f2`) — PARTLY CONFIRMED:
  `crates/gui/farhelm-grid-model/src/paths.rs:161-167` calls `crate::links::text_web_ranges(text)` unconditionally
  without any length cap and evaluates `text.encode_utf16().count() > MAX_TEXT_UNITS` (8192) without
  `.take(MAX_TEXT_UNITS + 1)`; `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:106,304` allows 2 MiB items (and
  even larger for the newest item) with no per-line cap. However, the secondary claim of full re-scans on every cursor
  blink, typing, hover, or scroll frame is refuted by `RowCache` in
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:2371-2407` (R-9AFFA), which skips rebuilding sentences unless
  `transcript.generation()` advances; only streaming deltas to a growing unwrapped line trigger repeated O(N) scans
  (O(N²) total). Spec tension: `crates/gui/farhelm-grid-model/CONTRACT.md` R-1A6GH says logical lines over 8192 UTF-16
  units are not linkified, while R-NGDBY detail exempts only paths. (2) Refused remote loopback disclosure reopens
  (`g20/f1`, `link/l25`) — CONFIRMED: `crates/gui/farhelm-gui/src/direct_agent/links.rs:346-354` checks
  `self.file_ready` (which gates on `self.refused.is_none()`) for `LinkTarget::File`, but calls `self.hint(url, cx)`
  without checking `self.refused.is_none()` for `LinkTarget::Web`, contradicting `self.refused`'s field comment
  (`links.rs:199`) and `terminal/attached.rs:2934-2936` (`!self.refusal_waits_for_hover`). (3) Missing `StatusShown`
  subscription (`g20/f2`) — CONFIRMED: `direct_agent/links.rs:224-225` only observes `files` and never subscribes to
  `files::StatusShown` (unlike `terminal/attached.rs:619-621,3248-3256`); `links.rs:512-522` lets `self.refusal` shadow
  `files.status_line(cx)`, and `links.rs:757-764` does not call `files.clear_status(cx)` on web refusal (unlike
  `attached.rs:2652`). (4) Terminal refusal parity gaps (`g20/f3`, `link/l15`, `link/l16`) — CONFIRMED: (a)
  `links.rs:571-583` keeps a clamped self-covering disclosure open over a stationary pointer rather than holding it back
  like `attached.rs:2271-2280,3006-3014` (documented in `direct_agent/INTERNALS.md` R-NFHM0 lines 450-451, conflicting
  with `CONTRACT/direct-agents.md` R-Z6HX9, `CONTRACT/file-links.md` R-FAJVX, `CONTRACT/terminal-links.md` R-5V0FF,
  `terminal/CONTRACT.md` R-8CCXS, `direct_agent/CONTRACT.md` R-99F5K); (b) `direct_agent/view.rs:3738-3752` renders link
  refusals only inline under overlays rather than raising via `layers::show_terminal_refusal` (`layers/CONTRACT.md`
  R-FV5SS, `attached.rs:3160-3228`), so an approval card can paint over the refusal (lower paint order confirmed; exact
  obscuration geometry unmeasured at runtime). (5) Hover not re-probed on scroll/tail-follow (`g20/f17`) — CONFIRMED:
  `direct_agent/view.rs:3754-3797` has no `on_scroll` or post-paint hover re-probe (unlike `attached.rs:2155-2158`), and
  `links.rs:262-284` checks only whether the row still holds the target, not whether the pointer still hits it (clicks
  remain safe because `capture_press`/`pressed` re-query `link_at`). Not covered by
  `plans/queue/link-and-tunnel-consent.md` (its PRs address cross-style link boundaries, unknown-vs-local gating, tab
  changes, normalized URL length, presentation timing, mixed gestures, and warning accessibility).
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: All five issues are real usability or terminal-parity
  defects in the direct-agent transcript, none require architectural redesign (terminal tabs already solve items 2–5
  cleanly), and aligning the two conflicting spec sentences removes ambiguity for future reviews.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: 1. In `crates/gui/farhelm-grid-model/src/paths.rs::text_links`, short-circuit the
  `MAX_TEXT_UNITS` (8192 UTF-16 units) check and skip both web-URL and path linkification past the limit (aligning
  `R-NGDBY` with `R-1A6GH`, with regression test). 2. In
  `crates/gui/farhelm-gui/src/direct_agent/links.rs::place_disclosure`, suppress web-link disclosures while
  `self.refused.is_some()` until the pointer moves to another link or leaves, matching file links and `AttachedTerminal`
  (with regression test for stationary repeat click). 3. In `TranscriptLinks::new` and `released`, subscribe to
  `files::StatusShown` to clear `self.refusal`/`self.refused` when a download or copy status updates, and clear `files`
  status when setting a web-link refusal (with regression test). 4. Bring `TranscriptLinks` into parity with
  `AttachedTerminal` for (a) holding back a clamped self-covering disclosure over a stationary pointer so clicks produce
  the "not visible" guidance, updating `direct_agent/INTERNALS.md` R-NFHM0 accordingly, and (b) raising the link refusal
  above approval cards via `layers::show_terminal_refusal` (with regression tests). 5. Re-probe or clear
  `TranscriptLinks` hover when the transcript scrolls or auto-follows new output so disclosures never stay pinned over
  scrolled-past rows (with regression test). If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

#### PR 02: `trailing-tunnel-failure-unmounted.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6). In `crates/gui/farhelm-gui/src/terminal/tunnels.rs:429-473`,
  `Tunnels::send_open` calls `start` with a `WeakEntity<Tunnels>` callback into `settled()`, which writes refusals to
  `self.failures`. Switching sessions replaces `*mounted` in `crates/gui/farhelm-gui/src/session_pane.rs:507-517`,
  dropping the old `TerminalSet` and its `Tunnels` entity. On remount,
  `crates/gui/farhelm-gui/src/direct_agent/view.rs:725-726` and
  `crates/gui/farhelm-gui/src/terminal/attached.rs:612-614` only reuse `Tunnels::while_closing` (`tunnels.rs:222-229`),
  which only retains entities during a close batch (`close_next` holds a strong `cx.entity()` at `tunnels.rs:533`). No
  GUI code reads settled refusals back from `OpKey::tunnels` in `operations.rs`. Also confirmed in
  `crates/farhelm-helm/src/tunnels.rs:447-474`: the listener is inserted into `state.tunnels.listeners` before spawning
  the native browser opener, so a browser launch failure leaves the listener active while its failure notice is lost on
  switch-away. Contradicts `CONTRACT/open-url-and-tunnels.md` R-14Z7Z ("Tunnel read, open and close failures show in a
  dismissible notice below the top row, even with no pill") and `CONTRACT/helm-connection.md` R-97RYH ("An action the
  user started is never lost silently"). `approvals/INTERNALS.md` R-CJBKS governs retiring before the open is sent after
  consent save, not an already-sent open. Not covered by `plans/queue/link-and-tunnel-consent.md`, `BUGS.md`, or
  `review_feedback_queue/FILTER.md` (switching sessions while an open runs is ordinary user behavior and the failure is
  permanently lost, not self-correcting).
- Decision: Accepted Q3 per-item recommendation (`fix code`: Farhelm already retains tunnel-close state across session
  switches so close notices aren't lost; doing the same for an in-flight tunnel open (and carrying an undismissed
  refusal back on remount) is small and keeps the error-reporting promise consistent.) on the 2026-12-12 triage page
  (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Preserve pending tunnel-open state and undismissed tunnel-open (and close) failure notices across
  session switches within the same UI session (e.g., by retaining per-session tunnel failure state or keeping the
  session's `Tunnels` entity alive while an open is in flight and carrying undismissed refusals into a remounted view
  until dismissed or a new UI session begins). Add regression coverage for a Cmd-click tunnel open failing while another
  session is selected and appearing when returning to the original session. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-tunnel-approval-failure.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main (04a8d5a6). `CONTRACT/open-url-and-tunnels.md` R-14Z7Z (lines 94-95, 357-364) states
  without qualification: "Tunnel read, open and close failures show in a dismissible notice below the top row, even with
  no pill; refreshing the list does not dismiss an open or close failure." In the helm,
  `crates/farhelm-helm/src/approvals.rs:582-585` sends the approval receipt (`receipt.send(())`) immediately before
  `crates/farhelm-helm/src/browser.rs:162-163` calls `crate::tunnels::open_agent_url(...)`; any bind/rewrite/opener
  failure from `crates/farhelm-helm/src/tunnels.rs:469-474` is returned to the requesting agent CLI
  (`farhelm agent open-url`, per R-WD0ER). On the GUI side, `crates/gui/farhelm-gui/src/approvals/tunnel.rs:148-161`
  only observes the approval answer receipt and calls `tunnels::opened_elsewhere(&session, cx)`, triggering
  `GET /api/sessions/{id}/tunnels`, whose response (`TunnelList` in `crates/farhelm-helm/src/tunnels.rs:479-484`) has no
  failure field. Thus desktop notices never learn about post-approval tunnel open failures. Crucially,
  `spec-lore/HISTORY.md:1116-1121` records that on 2026-12-11 R-14Z7Z was widened to name open failures specifically to
  match existing terminal/transcript behavior ("no behavior changed"), not to change the approval-card protocol. Not
  covered by `plans/queue/link-and-tunnel-consent.md`, `BUGS.md`, or `review_feedback_queue/FILTER.md`.
- Decision: Accepted Q5 per-item recommendation (`fix spec`: The spec history confirms the recent wording edit was
  intended only to describe existing terminal and transcript behavior with no protocol change; scoping the rule is tiny
  and avoids adding new helm-to-GUI error plumbing just to duplicate errors the requesting CLI already receives.) on the
  2026-12-12 triage page (submission 1). Planning priority (maintainer): queue this plan at the head of the queue as
  much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: Narrow `CONTRACT/open-url-and-tunnels.md` R-14Z7Z (summary and detail) so it clearly scopes the
  desktop tunnel notice's open failures to tunnel opens started from the desktop app (terminal or direct-agent
  transcript), noting that an approval card's Tunnel and open reports post-approval tunnel or browser opener failures
  back to the requesting `open-url` caller per R-WD0ER. Run `python3 -B scripts/spec-for check`. Remove the feedback
  file and its index entry.
- Execution: pending.

#### PR 04: `trailing-tunnel-gesture-summary.md`

- Outcome: `fix spec`.
- Assessment: Bundled 2-sub-item spec finding; both sub-items (2 of 2) confirmed on main (04a8d5a6): (1) `link/l10`: In
  `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md:69-70`, R-NFHM0's summary describes only recognition, drawn-text
  layout, and file-link routing, leaving drag/jitter/inert cancellation obligations solely in its detail (lines
  451-455), while lines 456-464 open with an unqualified "A web address opens on click as printed" and enumerate
  concrete helper names already documented in `direct_agent/links.rs` (`tunnels::follow_loopback_hover`,
  `Tunnels::hint`, `place_disclosure`, `tunnels::is_open_gesture`, `Tunnels::open`, `cx.open_url`,
  `tunnels::notice_line`). Similarly, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:72-75` R-99F5K's summary
  omits that a click without a visible hover is refused with the terminal's explanation (stated only in detail lines
  213-214). Both violate `.agents/spec-compliance-review.md:226-230` (conservative standalone summaries; no helper
  inventory in spec rules). (2) `link/l17`: `CONTRACT/open-url-and-tunnels.md` R-6D18Q (lines 49-50, 228-229) and
  R-EAST9 (lines 54-56, 236-238) state without qualification that plain clicks on terminal/transcript links open
  directly from the app and that remote terminal loopback links offer Cmd-click tunnels, omitting the terminal's
  pass-clicks-to-program-only setting (`CONTRACT/terminal-links.md` R-VSRPH, R-MMYJW, R-8W33D; implemented in
  `terminal/attached.rs:2639-2641,2849-2852` and `terminal/tunnels.rs:377-379`, whereas `direct_agent/links.rs:255-256`
  passes `false`). Note `CONTRACT/global.md` R-765KA says general statements need not repeat narrow exceptions
  everywhere, so whether sub-item 2 needs qualification is a judgment call. Not covered by
  `plans/queue/link-and-tunnel-consent.md` (its PR 01 edit to R-NFHM0 only updates the style-boundary sentence in
  detail, not the summaries or R-6D18Q/R-EAST9).
- Decision: Accepted Q5 per-item recommendation (`fix spec`: Spec summaries are meant to be safe to follow on their own
  during reviews and edits; tightening these two summary lines and adding a brief pointer to the terminal link setting
  is a tiny, zero-risk cleanup.) on the 2026-12-12 triage page (submission 1). Planning priority (maintainer): queue
  this plan at the head of the queue as much as possible so spec reviewers for remaining work see these fixes first.
- Completion criteria: 1. Update the summary lines of R-NFHM0 (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`)
  and R-99F5K (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`) so they mention drag/inert cancellation and the
  visible-disclosure refusal explanation (or point explicitly to detail), qualify R-NFHM0's opening sentence for web
  addresses, and trim redundant helper-function inventory from R-NFHM0's detail while keeping invariants intact. 2. In
  `CONTRACT/open-url-and-tunnels.md`, qualify R-6D18Q and R-EAST9 (summaries and details) to note that terminal web
  clicks follow the terminal link-handling choice (R-VSRPH), while direct-agent transcripts always handle clicks
  directly (R-Z6HX9, R-99F5K). 3. Run `python3 -B scripts/spec-for check`. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-tunnel-overlay.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6) for missing occlusion check on display-only overlays; exact pixel obscuration
  not measured at runtime. `crates/gui/farhelm-gui/src/direct_agent/links.rs:634-656` checks disclosure visibility via
  `disclosure::visibility` -> `layers::pointer_covers`, which checks only mouse-blocking hitboxes
  (`crates/gui/farhelm-gui/src/layers/CONTRACT.md` R-PKRA3). Display-only overlays—specifically the quick-launch
  sequence pill (`templates/armed.rs:231-266,365-378`), the launch pill, and keyboard-focus tooltips—paint above
  floating popovers without a mouse-blocking hitbox, and `templates/armed.rs:369-373` ends an armed sequence on
  capture-phase mouse down without blocking the press or preventing the previously obscured frame from admitting the
  click. Crucially, `layers/CONTRACT.md:419-427` R-3EVZS records this as a **known gap** (NOT an accepted gap): "Known
  gap against R-7RPY1 and R-M5XPE (a cover from another Farhelm surface refuses the click; the product rules are the
  intended behavior, R-STXSN): a display-only surface over the disclosure (the quick-launch sequence pill, the launch
  pill, a keyboard-focus tooltip) does not refuse the click." `CONTRACT/terminal-links.md` R-7RPY1 and
  `CONTRACT/file-links.md` R-M5XPE cite R-3EVZS as a known gap too. Because R-3EVZS marks this as unfixed against
  intended product behavior rather than accepting it with rationale, it does NOT qualify for `covered_spec`.
  `plans/queue/link-and-tunnel-consent.md:415-416` explicitly keeps R-3EVZS intact ("subject to the named display-only
  gap"), so it is NOT `covered_plan`. Not in `BUGS.md` or `review_feedback_queue/FILTER.md`.
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: The product spec already says the cover check is the
  intended behavior, and tracking the painted rectangles of the three display-only overlay slots in the layer manager is
  straightforward and closes the gap uniformly for both terminals and direct-agent transcripts.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Track the painted bounds of display-only surfaces drawn above floating popovers (quick-launch
  sequence pill, launch pill, keyboard-focus tooltip) in the layer manager and include them in `layers::pointer_covers`
  (or the disclosure visibility check) so any display-only overlay covering a terminal or direct-agent link/file
  disclosure refuses the click with the standard "not visible" explanation. Remove the known-gap caveats from
  `layers/CONTRACT.md` R-3EVZS, `CONTRACT/terminal-links.md` R-7RPY1, and `CONTRACT/file-links.md` R-M5XPE, and add
  regression coverage for a sequence pill overlapping a remote loopback disclosure in a direct-agent transcript. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 06: `trailing-close-busy.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection (timing of zero-frame vs mid-display erasure not
  measured at runtime). In `crates/gui/farhelm-gui/src/terminal/tunnels.rs:481-495`, `Tunnels::close` sets
  `self.closing = true` and starts a close batch on `OpKey::tunnels(&self.session)`. The tunnel list only disables close
  buttons (`tunnels.rs:1086,1103`), leaving link gestures active in both terminals and direct-agent transcripts
  (`direct_agent/links.rs:768-772`, `terminal/attached.rs:2659-2664`). A Cmd-click during the close hits `Tunnels::open`
  -> `send_open` -> `start` (`tunnels.rs:446-463`), where `operations.start` returns `Err(NotStarted::Busy(_))` and line
  460 writes `self.failures = vec![BUSY]`. When the close batch finishes (`tunnels.rs:504-510`), `close_next`
  unconditionally executes `self.failures = failures;` (empty on success, or containing an earlier close error),
  overwriting the busy refusal. Contradicts `CONTRACT/open-url-and-tunnels.md` R-14Z7Z, `CONTRACT/helm-connection.md`
  R-97RYH, and `CONTRACT/global.md` R-0GZCQ. Not covered by `plans/queue/link-and-tunnel-consent.md` or `BUGS.md`. Not
  marked `covered_filter` under "Rare, self-correcting glitches and imprecise diagnostics" because the independent check
  (DR30) noted the window spans the full close batch (including multi-tunnel `Close all`) and an already-visible notice
  can vanish mid-view, and `review_feedback_queue/FILTER.md` states that unclear matches do not match.
- Decision: Accepted Q3 per-item recommendation (`fix code`: The fix is only a few lines in one file, cleanly satisfies
  the rule that tunnel failures stay visible until dismissed, and avoids confusing silent no-ops during a multi-tunnel
  Close all.) on the 2026-12-12 triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Prevent a finishing tunnel close batch in
  `crates/gui/farhelm-gui/src/terminal/tunnels.rs::close_next` from discarding a busy refusal recorded while the close
  was in flight (e.g., keep busy/open refusals separate from the batch's accumulated close failures, or append rather
  than replacing `self.failures` when a later busy notice was recorded). Add a regression test verifying that a
  Cmd-click refused as busy during a pending close keeps its refusal notice visible after the close succeeds until
  dismissed or a newer tunnel action starts. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
- Execution: pending.

#### PR 07: `trailing-tunnel-stale-alias.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) and `clearly_settled` under `CONTRACT/hosts-connection.md` R-SD8RV. In
  `crates/farhelm-helm/src/tunnels.rs:516-522`, `GET /api/sessions/{id}/tunnels` populates `host_name` from the host's
  display name at read time. In `crates/gui/farhelm-gui/src/terminal/tunnels.rs:104,265-270,380-393,580-601`, `Tunnels`
  caches `snapshot.host_name` and `Tunnels::stale(remote, cx)` checks only `consent_read != pushed_consent(cx)` after
  the first read—never checking whether the host's alias/display name changed. `session_pane.rs:494-534` keeps the open
  session mounted across a host rename, and `direct_agent/view.rs:2434-2445` (plus `terminal/attached.rs`) only calls
  `stale()`, so `Tunnels::hint`, the tunnel pill, and close notices continue displaying the old alias indefinitely (even
  if reassigned to another host), while clicks still route by session ID (`tunnels.rs:430-440`). Meanwhile,
  `HostView::name` (`crates/farhelm-proto/src/ui_channel.rs:989-991`) and `SessionRow` already push the live display
  name on rename, and `direct_agent/links.rs:364-365` already comments `(a tunnel opened, the host renamed)` assuming
  renames refresh the hint. Directly contradicts R-SD8RV (`CONTRACT/hosts-connection.md:39-40,265-273`, no
  `open-question:`): "A host's optional alias replaces its destination everywhere except host details; aliases are
  unique among host display names, and the local host may have one." Also contradicts R-EAST9 / R-99F5K's host-naming
  requirement. Not covered by `plans/queue/link-and-tunnel-consent.md`, `BUGS.md`, or `review_feedback_queue/FILTER.md`.
  Basis: All three `clearly_settled` conditions hold on main (04a8d5a6): (a) `CONTRACT/hosts-connection.md` R-SD8RV
  states verbatim with no `open-question:`: "A host's optional alias replaces its destination everywhere except host
  details; aliases are unique among host display names, and the local host may have one." (with
  `CONTRACT/open-url-and-tunnels.md` R-EAST9 requiring the tunnel hover to name the host); (b) current code in
  `crates/gui/farhelm-gui/src/terminal/tunnels.rs:265-270,380-393` contradicts it by caching `snapshot.host_name` and
  never updating it on host rename; (c) the fix follows directly using the already-pushed host display name
  (`HostView::name`, with fallback to `snapshot.host_name`) with no design choice, no spec change, and overturning no
  deliberate choice (`direct_agent/links.rs:365` already assumes host renames update the hint).
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Resolve the session's current host display name from the pushed store (`SessionRow` /
  `HostView::name`, falling back to `snapshot.host_name` when unlisted) or invalidate/refresh `Tunnels` when the host's
  pushed display name changes, so `Tunnels::hint`, the tunnel pill, tunnel list, and close notices immediately reflect
  host renames in both terminals and direct-agent transcripts without requiring a session switch or consent change. Add
  regression coverage verifying that renaming a host updates subsequent and open tunnel hover hints. Size gate: if the
  total diff across code, tests, and docs exceeds about 100 lines (excluding `TRIAGE_OUTCOMES.md`, queue removal, and
  changelog fragment), block execution and bring the item back to the maintainer. If execution reveals significant
  complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No
  line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 08: `trailing-repeated-hover.md`

- Outcome: `fix code`.
- Assessment: Confirmed on main (04a8d5a6) by source inspection. In
  `crates/gui/farhelm-gui/src/direct_agent/links.rs:134-148`, `Hover` identifies a link by `(row, link, target)`,
  whereas `Disclosure` (`links.rs:169-182`) stores only `link: LinkTarget` and `hint: Option<HostSentence>`, omitting
  `row` and `link` ordinal. Unlike `LinkTarget::File(LinkRange::Span { row, range, path })`, `LinkTarget::Web(String)`
  carries only the URL string. Consequently, in `place_disclosure` (`links.rs:346-375`), `current` evaluates
  `wanted.as_ref().map(|(link, _, hint)| (link, hint.as_ref())) == Some((&shown.link, shown.hint.as_ref()))`. When the
  pointer moves directly between two occurrences of the same remote loopback URL without an intervening empty-hover
  frame: (1) the disclosure keeps the first copy's anchor position (`shown.at`); and (2) if the first copy's disclosure
  was dismissed without a press (e.g., Escape reaching `focus.rs` while focus is outside the empty prompt editor,
  setting `shown.dismissed = true`), the second copy inherits `dismissed == true`, shows no preview, and clicking it is
  refused as `Hidden::NotVisible` (`links.rs:645-655,757-763`). By contrast, `terminal/attached.rs:2938-2958` keys
  `TerminalLink` by cell ranges and `dismissed_at` by grid cell. Relates to `direct_agent/INTERNALS.md` R-NFHM0 (line
  445: "A hover is the row, the link's number in the row and what it does") and `direct_agent/CONTRACT.md` R-99F5K. Not
  covered by `plans/queue/link-and-tunnel-consent.md`, `BUGS.md`, or `review_feedback_queue/FILTER.md` (DR34 noted
  moving between adjacent links needs no race).
- Decision: Accepted Q3 per-item recommendation (`fix code`: File links and terminal tabs already key disclosures to the
  exact link occurrence; adding the row and link index to web disclosures is a tiny, clean fix that eliminates an
  awkward stale-dismissal refusal.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Key `Disclosure` in `crates/gui/farhelm-gui/src/direct_agent/links.rs` by the hovered occurrence
  `(row, link)` in addition to `target` and `hint` (matching `Hover::same_link` and `FileLinks`), so moving directly
  between two identical remote loopback links repositions the disclosure at the new copy and clears any prior Escape
  dismissal. Add regression tests for moving directly between adjacent identical remote loopback links both with and
  without prior dismissal. If execution reveals significant complexity the plan didn’t anticipate, use `queue block` on
  that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 09: `trailing-tunnel-consent-save.md`

- Outcome: `fix spec+code`.
- Assessment: Confirmed on main (04a8d5a6) as a real spec-vs-spec conflict and code behavior. In
  `crates/gui/farhelm-gui/src/terminal/tunnels.rs:414-421` (`Tunnels::open`) and `745-752` (`ask_consent_about` for
  Settings and approval cards), the "Allow tunnels from remote sessions?" dialog uses `prompt::ask`
  (`prompt.rs:1462-1498`, `Action::Once`), which closes the dialog immediately on Allow before `save_consent`
  (`PUT /api/preferences` with `{"tunnel_consent": true}`, `tunnels.rs:677-710`) settles. If the preferences save fails
  (helm store error or `NotStarted::Busy`), `allow_then_open` (`tunnels.rs:713-720`) reports the error to `Tunnels::say`
  (shown in the tunnel notice over the terminal/transcript) rather than inside the dialog, with no in-dialog retry.
  Contract conflict: (1) `crates/gui/farhelm-gui/src/prompt/CONTRACT.md` R-GYPW2 (lines 359-363) requires that "An
  answer whose action can fail keeps its question open, every answer frozen, until the action reports how it went:
  success closes the question as any answer does, and failure shows the reason inside it and arms the answers again"
  (with R-VMEW7 focus rules and R-X70QV `ask_fallible` + `keeps_focus_on_empty_click`), and `CONTRACT/global.md` R-0GZCQ
  states "a dialog never closes as though a failed operation succeeded"; (2) however,
  `crates/gui/farhelm-gui/src/approvals/INTERNALS.md` R-CJBKS (lines 109-115) explicitly states "The warning's Allow
  closes it before the consent save comes back", and `crates/gui/farhelm-gui/src/terminal/attached/tests.rs:6506-6530`
  (`a_second_allow_while_consent_is_still_saving_says_so`) pins that close-before-save flow—without justifying an
  exception to R-GYPW2 or R-0GZCQ. Not covered by `plans/queue/link-and-tunnel-consent.md` (its "Must honor" lists
  R-CJBKS unchanged), `BUGS.md`, or `review_feedback_queue/FILTER.md`.
- Decision: Accepted Q3 per-item recommendation (`fix spec+code`: The app already has a standard fallible-dialog
  mechanism built for exactly this kind of preference-saving confirmation (like the YOLO and host-removal dialogs);
  using it here resolves the spec conflict, gives in-dialog retry on failure, and naturally prevents overlapping
  warnings while a save is in flight.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: If `fix spec+code`: convert the shared tunnel consent dialog
  (`terminal/tunnels.rs::consent_question`, `open`, `ask_consent_about`) to a fallible centered prompt
  (`keeps_focus_on_empty_click` + `prompt::ask_fallible`) so it stays open with frozen answers while
  `PUT /api/preferences` is in flight, shows save failures inside the dialog with retry (per R-GYPW2, R-VMEW7, R-X70QV),
  closes on save success (leaving any subsequent tunnel-open failure to the session's tunnel notice per R-14Z7Z),
  updates `approvals/INTERNALS.md` R-CJBKS and the busy-consent test accordingly, and adds regression coverage for a
  failed consent save and retry on the transcript path. If `fix spec`: document the deliberate close-before-save
  exception and its rationale in `prompt/CONTRACT.md` R-GYPW2 and `approvals/INTERNALS.md` R-CJBKS, noting where each
  caller surfaces a failed consent save. If execution reveals significant complexity the plan didn’t anticipate, use
  `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the feedback file and
  its index entry.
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

Scope review found two plan-level improvements and six concrete reuse/minimal-design findings across the 9 PRs. First,
PR 03 (trailing-tunnel-approval-failure.md) and PR 04 (trailing-tunnel-gesture-summary.md) are pure spec fixes with
explicit maintainer priority to queue at the head of the queue ahead of remaining work, and neither depends on or
conflicts with link-and-tunnel-consent.md; splitting them into a head-of-queue spec-only plan fulfills that priority.
Second, grouping the remaining 7 code/spec+code PRs by module affinity (direct_agent/links.rs pair together;
terminal/tunnels.rs quartet together) avoids revisiting place_disclosure and Tunnels.failures across distant commits.
Per-PR findings: PR 01 should extract RefusalPill/RaisedRefusal into terminal/disclosure.rs (close reuse-vs-duplication
call, recommended over copying AttachedTerminal's 75-line handoff), mirror held_back_file for clamped file links, and
reuse origin_recorder rather than adding scroll listeners; PR 02 should generalize ClosingTunnels into one PerSession
store keeping weak active handles (preserving Subject::of and R-CJBKS drop semantics) plus persisted undismissed
failures; PR 05 should track inner pill/tooltip bounds centrally in layers.rs/layers/beside.rs as a last-rendered-frame
snapshot (avoiding viewport-sized PlacedLate wrappers and capture-phase hide_pill races); PR 06 needs only a 2-line
failures merge in close_next; PR 07 should use live store lookup (session_host_name) plus a Tunnels store-rename notify
instead of HTTP re-fetch; and PR 09 should unify Tunnels::open and ask_consent_about on prompt::ask_fallible while
removing now-dead out-of-dialog consent-error plumbing and updating affected tests in settings.rs and
approvals/tunnel.rs as well as terminal/attached/tests.rs.

Recommended structure: split the two pure-spec outcomes (trailing-tunnel-approval-failure.md on
CONTRACT/open-url-and-tunnels.md R-14Z7Z; trailing-tunnel-gesture-summary.md on direct_agent/INTERNALS.md R-NFHM0,
direct_agent/CONTRACT.md R-99F5K, CONTRACT/open-url-and-tunnels.md R-6D18Q & R-EAST9) into a head-of-queue spec-only
plan with no dependency on link-and-tunnel-consent.md, honoring the maintainer's recorded priority. Order the 7
code/spec+code PRs in tunnels-and-transcript-links (after link-and-tunnel-consent.md) by module affinity: (1)
trailing-direct-agent-link-detection-and-disclosure-bugs.md — short-circuit MAX_TEXT_UNITS in
crates/gui/farhelm-grid-model/src/paths.rs::text_links + align CONTRACT.md R-NGDBY; in
crates/gui/farhelm-gui/src/direct_agent/links.rs gate place_disclosure on self.refused.is_none(), reuse
files::StatusShown and FileLinks::clear_status, hold back clamped self-covering disclosures with held_back_file parity
(updating direct_agent/INTERNALS.md R-NFHM0), extract RefusalPill/RaisedRefusal into
crates/gui/farhelm-gui/src/terminal/disclosure.rs for both AttachedTerminal and TranscriptLinks via
layers::show_terminal_refusal, and reuse TranscriptLinks::origin_recorder (direct_agent/view.rs:4011) for post-paint
hover re-probe; (2) trailing-repeated-hover.md — add (row, link) occurrence identity to Disclosure in
direct_agent/links.rs (place_disclosure, click_visibility, pressed); (3) trailing-tunnel-overlay.md — record
last-rendered-frame inner content bounds of launch_pill, pill (PlacedLate in crates/gui/farhelm-gui/src/layers.rs) and
tooltip card (PlacedBeside in crates/gui/farhelm-gui/src/layers/beside.rs) on LayerStack, check them in
layers::pointer_covers via terminal/disclosure.rs::visibility(drawn, window, cx), and remove known-gap caveats in
layers/CONTRACT.md R-3EVZS, CONTRACT/terminal-links.md R-7RPY1, CONTRACT/file-links.md R-M5XPE; (4)
trailing-tunnel-failure-unmounted.md — generalize ClosingTunnels/Tunnels::while_closing in
crates/gui/farhelm-gui/src/terminal/tunnels.rs into one SessionTunnels PerSession store (weak active handles kept alive
only by in-flight send_open/close_next callbacks + persisted undismissed failures map) with Tunnels::for_session used by
direct_agent/view.rs:725 and terminal/attached.rs:612; (5) trailing-close-busy.md — in terminal/tunnels.rs::close_next
completion branch merge any undismissed self.failures with close failures; (6) trailing-tunnel-stale-alias.md — add
session_host_name beside session_is_remote in terminal/tunnels.rs (fallback snapshot.host_name), pass cx into
hint/host/mapping_raw, and observe pushed host-name changes in Tunnels to cx.notify() on rename; (7)
trailing-tunnel-consent-save.md — add keeps_focus_on_empty_click to consent_question and unify Tunnels::open,
ask_consent, and ask_consent_about in terminal/tunnels.rs on prompt::ask_fallible + layers::above_approval_region, drop
dead out-of-dialog consent-error plumbing in settings.rs:1479-1492, approvals/tunnel.rs:96,135 and
approvals/region.rs:378-392, and update approvals/INTERNALS.md R-CJBKS plus tests in terminal/attached/tests.rs,
settings/tests.rs, approvals/tunnel_tests.rs, and direct_agent/tests.rs.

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
`cargo xtask records path plan/tunnels-and-transcript-links` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open `plan/tunnels-and-transcript-links/*`
PRs exist on GitHub, read the entire log, all open `plan/tunnels-and-transcript-links/*` PRs, and any `## Decisions`
section on `main@origin`, cross-check against GitHub (GitHub is authoritative for what was pushed), and complete the
resume check per `plans/.agents/executing.md`, "Executing one plan", step 7 before doing new work. If neither exists,
this is a fresh start.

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
  on `main@origin` (or on this plan's own open `plan/tunnels-and-transcript-links/*` PRs when resuming, after a careful
  rebase onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/tunnels-and-transcript-links/<nn>-<short-name>` (for example
  `plan/tunnels-and-transcript-links/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/tunnels-and-transcript-links/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/tunnels-and-transcript-links executor -m 'push <bookmark>'`), then push
  the bookmark, and log the pushed commit ID in `plan/tunnels-and-transcript-links`'s `log.md`
  (`plans/.agents/executing.md`, step 9).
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

- **Status file:** `farhelm-plan-tunnels-and-transcript-links-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/tunnels-and-transcript-links`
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

Log major design and implementation decisions in `plan/tunnels-and-transcript-links`'s `log.md` as they happen with a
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

This goal is done when the linear stack of open draft `plan/tunnels-and-transcript-links/*` PRs (open, not ready, not
merged) covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/direct-agents.md CONTRACT/file-links.md CONTRACT/global.md CONTRACT/helm-connection.md CONTRACT/hosts-connection.md CONTRACT/open-url-and-tunnels.md CONTRACT/terminal-links.md crates/farhelm-helm/src/approvals.rs crates/farhelm-helm/src/browser.rs crates/farhelm-helm/src/tunnels.rs crates/farhelm-proto/src/ui_channel.rs crates/gui/farhelm-grid-model/CONTRACT.md crates/gui/farhelm-grid-model/src/paths.rs crates/gui/farhelm-gui/src/approvals/INTERNALS.md crates/gui/farhelm-gui/src/approvals/tunnel.rs crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md crates/gui/farhelm-gui/src/direct_agent/links.rs crates/gui/farhelm-gui/src/direct_agent/transcript.rs crates/gui/farhelm-gui/src/direct_agent/view.rs crates/gui/farhelm-gui/src/layers/CONTRACT.md crates/gui/farhelm-gui/src/prompt/CONTRACT.md crates/gui/farhelm-gui/src/session_pane.rs crates/gui/farhelm-gui/src/terminal/attached.rs crates/gui/farhelm-gui/src/terminal/attached/tests.rs crates/gui/farhelm-gui/src/terminal/tunnels.rs scripts/spec-for
python3 -B scripts/spec-for --part open-url-and-tunnels
python3 -B scripts/spec-for --part terminal-links
python3 -B scripts/spec-for --part direct-agents
python3 -B scripts/spec-for --part file-links
```

### Must honor

- R-0GZCQ — Surface every tunnel/file/consent failure visibly, and never close the tunnel consent dialog before PUT
  /api/preferences succeeds.
- R-KJ5VF — Keep terminal, direct-agent transcript, Settings, and approval-card controls consistent on shared link,
  refusal, alias, and tunnel-consent behavior.
- R-BN9KY — Treat remote host aliases, URLs, and agent output as untrusted data, preserving escaping and trust
  boundaries.
- R-569FE — Preserve remote-host link and tunnel click-disclosure protections against agent output and accidental
  clicks.
- R-48XTJ — Add no per-harness or per-provider branches outside the exhaustive dispatch homes.
- R-7NVTN — Add no start-up sweeps or inter-process locking.
- R-1A6GH — Enforce the 8,192 UTF-16 unit logical-line ceiling in text_links with short-circuiting so over-long lines
  are not linkified.
- R-458GX — Keep program hyperlinks limited to HTTP(S) and parsed serialization.
- R-PZBP1 — Only printed paths name files, never program hyperlinks.
- R-JTMKN — Introduce no hover cache or shell directory tracking for file links.
- R-FAJVX — Refuse clicks on clipped, held-back, or covered disclosures (including display-only overlays) with the
  visible move-pointer/enlarge-window explanation.
- R-Y1J1E — Keep link refusal explanations raised above approval cards while leaving cards keyboard-answerable.
- R-HDDB6 — Check each file hover afresh, cancel when the pointer leaves or scrolls off the link, and avoid re-checking
  a resting pointer on unchanged text/target/position.
- R-9XT34 — Keep download status visible at the top of the surface without being shadowed by older click refusals.
- R-NY7J3 — Keep copy status visible and clear older click refusals when copy status updates.
- R-WSGMQ — Keep approval cards answerable and usable while link refusals or dialogs are open.
- R-WD0ER — Keep post-approval tunnel and opener failures reported to the requesting farhelm agent open-url caller with
  nonzero exit.
- R-RN9SB — Keep the exact remote loopback/wildcard tunnel-offer host set with no local-host offer.
- R-Q7TQ3 — Keep approval-card Tunnel and open sharing the same consent warning and lifetime without granting host-wide
  permissions.
- R-MDZQ8 — Leave an approval card pending if tunnel consent save fails or is refused.
- R-NM54E — Keep the prominent 127.0.0.1 shared-cookie and private-network warning in the fallible consent dialog.
- R-Z0J91 — Keep tunnel consent off until the helm commits tunnel_consent: true, and close existing tunnels when turned
  off in Settings.
- R-6D9A7 — Keep tunnel consent controls Mac-only.
- R-4BWD2 — Keep the unauthenticated-listener disclosure in the tunnel warning.
- R-C5RDQ — Keep tunnel listeners scoped to session/helm lifetime, surviving stop/restart and closing on session delete
  or quit.
- R-AJBAY — Keep tunnel pill mapping/count readable with both ports visible, long host names ellipsized, and current
  host alias reflected.
- R-SGXW9 — Keep Close all attempting each listed tunnel in order and preserving all close failures alongside any busy
  open refusal.
- R-SD8RV — Show a host's current alias everywhere outside host details, updating tunnel hints, pills, lists, and close
  notices on rename.
- R-G048R — Never key host lookups by short name or display name.
- R-VQKYV — Key retained per-session tunnel state and store lookups by full entry-bound SessionRef, never bare session
  IDs.
- R-B37QE — Keep sessions sharing a bare ID on different host entries isolated in retained tunnel failure state.
- R-GCBXV — Treat container sessions as remote for localhost tunnels even on the helm's own machine.
- R-6VNWV — Require persisted tunnel_consent == Some(true) before publishing a tunnel.
- R-05VEM — Preserve session-delete and quit tunnel cleanup invariants.
- R-XVKZJ — Preserve terminal_link_click (intercept/both/program) semantics on terminal web links.
- R-6XCCZ — Rely on pushed state arriving before the command reply when closing the fallible consent dialog on success.
- R-898GY — Do not optimistically apply tunnel_consent: true before the helm replies.
- R-FP9RZ — Read the coherent pushed host display name from the store rather than caching stale names across renames.
- R-STXSN (INTERNALS.md): Product parts govern observable behavior over module specs.
- R-48XTJ (INTERNALS.md): Keep per-harness and per-provider decisions in exhaustive dispatch.
- R-S6GA7 (INTERNALS.md): Accepted helm tunnel-open and preference-save requests stay server-owned.
- R-7NVTN (INTERNALS.md): Add no startup sweeps or inter-process locking without maintainer approval.
- R-KJ5VF (CONTRACT/global.md): Equivalent controls across terminals, transcripts, Settings, and cards share state and
  behavior.
- R-0GZCQ (CONTRACT/global.md): Surface actionable errors and never close a dialog as though a failed save succeeded.
- R-BN9KY (CONTRACT/global.md): Treat remote supervisor messages and agent output as untrusted.
- R-569FE (CONTRACT/global.md): Preserve accidental-click and link-disclosure safeguards against agent output.
- R-VSRPH (CONTRACT/terminal-links.md): Keep PTY web-link click choice live and separate from direct-agent transcripts.
- R-5V0FF (CONTRACT/terminal-links.md): Hold back a hover display that can only fit over the link itself so clicks are
  refused.
- R-Y6G4A (CONTRACT/terminal-links.md): Dragging across a link never opens it while small click jitter still counts as a
  click.
- R-Z6HX9 (CONTRACT/direct-agents.md): Open direct-agent transcript web and file links under disclosure and escape rules
  regardless of PTY link choice.
- R-TVR0D (CONTRACT/direct-agents.md): Escape every piece of host or agent text in the direct-agent surface and
  accessible names.
- R-97RYH (CONTRACT/helm-connection.md): Never silently lose a user-started tunnel action's failure within a UI session.
- R-PT9X1 (CONTRACT/helm-connection.md): A UI-channel break resets the whole window through one path, dropping transient
  tunnel state.
- R-KD04V (CONTRACT/helm-connection.md): Open dialogs and transient state start over on a reset.
- R-2N7QS (CONTRACT/helm-connection.md): Track no per-action fate across a UI-session reset.
- R-G9KB0 (CONTRACT/helm-connection.md): Actions act on the shown frame's target, consent, and preconditions.
- R-YT23K (CONTRACT/helm-connection.md): Explicit disclosure and confirmation guards hold even against early input.
- R-R6TZG (CONTRACT/keyboard-focus.md): Expose consent, warning, and refusal status text to assistive technology.
- R-4PAGG (CONTRACT/keyboard-focus.md): Tunnel consent warning starts focus on Cancel.
- R-8E0C9 (CONTRACT/keyboard-focus.md): Refused consent save moves focus to Cancel only if the user has not moved on.
- R-DK175 (CONTRACT/keyboard-focus.md): Closing the tunnel consent warning returns focus to where it was before opening.
- R-2805S (CONTRACT/keyboard-focus.md): Close the tunnel consent warning when its subject goes or on reset.
- R-CST41 (CONTRACT/templates-quick-launch.md): Keep the quick-launch sequence pill non-focusing and
  pointer-transparent.
- R-APRGK (CONTRACT/templates-quick-launch.md): Keep sequence cancellation on click while capturing rendered-frame cover
  before clearing.
- R-ZAXXN (CONTRACT/settings-and-preferences.md): Report failed preference saves and discard the attempted change.
- R-9VCZC (CONTRACT/settings-and-preferences.md): Never auto-retry a failed preference save.
- R-56SP9 (CONTRACT/settings-and-preferences.md): Keep Settings open while a dialog opened from it still awaits input.
- R-07RYQ (CONTRACT/security.md): Escape host-supplied text everywhere outside raw terminal output.
- R-7KPFS (crates/gui/farhelm-gui/src/components/CONTRACT.md): Keep host display names as typed HostText from decode
  onward.
- R-BHA03 (crates/gui/farhelm-gui/src/components/CONTRACT.md): Draw host text only through the shared escaping and
  isolating element.
- R-3K9DF (crates/gui/farhelm-gui/src/components/CONTRACT.md): Keep link recognition confined to untouched plain
  stretches.
- R-V21EK (crates/gui/farhelm-gui/src/components/CONTRACT.md): Isolate host values inside HostSentence.
- R-N9C6S (crates/gui/farhelm-gui/src/components/CONTRACT.md): Combine host text with app wording only via HostSentence.
- R-95RYK (crates/gui/farhelm-gui/src/components/CONTRACT.md): Hover help names host values only via HostSentence, drawn
  and described escaped.
- R-CZFGC (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md): Share session tunnels with shell tabs and hide notices
  while inert.
- R-Q76YA (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Preserve transcript tail-following and scrolled-up row
  stability when refreshing hovers.
- R-9AFFA (crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md): Preserve transcript item/byte bounds and row-cache
  invalidation.
- R-00MG6 (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Keep the sequence pill above every layer without being a
  layer.
- R-FQ0R9 (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Keep pills and tooltips display-only with no mouse-blocking
  hitboxes.
- R-TP5EW (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Pills never count as open layers for any_open, Tab trap,
  focus recovery, or Escape.
- R-FV5SS (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Use layers::show_terminal_refusal with placeholder space, no
  pointer input, and lowering when pointer leaves.
- R-GZTRS (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Preserve z-order ladder rungs and lower link refusals while a
  focus layer holds the keyboard.
- R-2B4KQ (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Raise link refusals only while the disclosure panel is held
  back so they never block disclosures.
- R-4PRNS (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Raise the tunnel warning box above the approval region
  regardless of opener.
- R-JTDP4 (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Keep the raised tunnel warning's veil below approval cards.
- R-PCB77 (crates/gui/farhelm-gui/src/layers/CONTRACT.md): Set keeps_focus_on_empty_click to match R-K8WN2's product
  list.
- R-GYPW2 (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): Keep the fallible tunnel warning open with frozen answers
  until the consent save settles.
- R-VMEW7 (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): Keep focus on Allow during save and move to Cancel on refusal
  unless the user moved on.
- R-HJR7J (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): Respect the moved-on test before moving focus to Cancel after
  a refusal.
- R-53Q3V (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): Count presses on the warning or empty space as moving on
  before a refusal.
- R-X70QV (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): Pair prompt::ask_fallible on a centered question with
  keeps_focus_on_empty_click.
- R-PT006 (crates/gui/farhelm-gui/src/prompt/CONTRACT.md): Close the fallible tunnel warning mid-attempt on subject loss
  or reset, doing nothing when it settles.
- R-YC8V2 (crates/gui/farhelm-gui/src/prompt/INTERNALS.md): Hold veil and Escape dismissals while a fallible consent
  save is unsettled.
- R-PFA82 (crates/gui/farhelm-gui/src/store/CONTRACT.md): Keep retained per-session tunnel state under the UI-session
  owner so resets drop it.
- R-H800G (crates/gui/farhelm-gui/src/store/CONTRACT.md): Read pushed host display names from the store instead of
  caching stale copies.
- R-TA0MY (crates/gui/farhelm-gui/src/store/CONTRACT.md): Observe the current UI session's store via
  session::observe_current.
- R-1ASHS (crates/gui/farhelm-gui/src/store/CONTRACT.md): Run tunnel commands in the app-level operation store so they
  outlive unmounted views.
- R-RY5HT (crates/gui/farhelm-gui/src/store/CONTRACT.md): Keep OpKey::tunnels and OpKey::preferences typed-key exclusion
  intact.
- R-NFHE1 (crates/gui/farhelm-gui/src/store/CONTRACT.md): Keep the verbatim busy refusal text ("Another tunnel action is
  still waiting").
- R-8CCXS (crates/gui/farhelm-gui/src/terminal/CONTRACT.md): Match AttachedTerminal's holdback of a clamped
  self-covering display over a stationary pointer.
- R-7V1TS (crates/gui/farhelm-gui/src/terminal/INTERNALS.md): Keep link hover identity keyed by occurrence and target.
- R-5MHWF (crates/gui/farhelm-gui/src/terminal/INTERNALS.md): Capture rendered-frame cover checks at mouse down before
  popovers or armed sequences dismiss and retain refusals through release.
- R-MFT3Y (crates/gui/farhelm-gui/src/terminal/INTERNALS.md): Show the full parsed target in the link disclosure.
- R-STXSN — Product parts govern observable behavior; surface conflicts rather than resolving silently.
- R-SMCM7 — Treat maintainer-confirmed rules (R-14Z7Z, R-6D18Q) as authoritative and reconcile history.
- R-F64VS — Do not edit maintainer-confirmed product rules without explicit maintainer approval of the wording.
- R-4DGJ9 — Reconcile detailed module contracts alongside any confirmed product-rule change.
- R-QDBET — Keep all changes in Rust within the workspace.
- R-5HAG9 — Introduce no non-Rust runtime code in the GPUI desktop app.
- R-48XTJ — Add no per-harness or per-provider branches in shared code.
- R-S6GA7 — Keep accepted helm/supervisor mutations server-owned across client disconnects.
- R-CWTPV — Do not add step-by-step disconnect cleanup instead of server-owned tasks.
- R-7NVTN — Add no startup sweeps or inter-process locking without maintainer approval.
- R-KJ5VF — Keep equivalent controls across terminals, direct-agent transcripts, Settings, and approval cards consistent
  and sharing state.
- R-0GZCQ — Surface every failed operation with a concrete actionable error, and never close a dialog as though a failed
  operation succeeded.
- R-569FE — Defend against untrusted remote-host/agent output and accidental user clicks without disproportionate
  guards.
- R-BN9KY — Treat remote supervisor and agent-controlled output as untrusted; keep redaction and escaping intact.
- R-7RVP9 — Keep localhost tunnels riding the existing helm-to-supervisor link and loopback edge.
- R-X654M — Add no outbound connections outside the documented inventory.
- R-B9WN9 — Keep direct-agent transcript behavior confined to directly integrated agents without displacing raw terminal
  mode.
- R-C3KTG — Keep GUI crates free of any direct or transitive dependency on farhelm-helm.
- R-07KG1 — Read helm state in the GUI only over the UI channel, terminal/direct-agent stream, or HTTP API.
- R-9ET1B — Keep farhelm-desktop as the sole crate linking both GUI and helm.
- R-PYF94 — Keep unwrap_used and expect_used denied in non-test GUI and helm-client code.
- R-WKWRY — Keep cargo clippy --all-targets -- -D warnings green.
- R-G77EW — Keep raw TUI primary for terminal sessions and structured rendering for direct-agent surfaces only.
- R-E29QB — Add no prompt composer or message abstraction to raw terminal sessions.
- R-K1MAG — Keep a direct agent's main tab as its transcript and its shell tabs as ordinary terminals.
- R-0776A — Keep mixed helm/supervisor versions interoperating without changing the wire protocol.
- R-HECB1 — Do not break helm-supervisor protocol compatibility.
- R-JS9B1 — Keep same-version wire framing and messages unchanged.
- R-5V0X2 — Add no cross-protocol-version shims or codecs.
- R-FZ8NX — Keep persisted data formats and defaults unchanged.
- R-ZAXXN — Report failed Settings preference saves and discard the attempted change without auto-retry.
- R-NR1D5 — Keep Settings close waiting for direct in-flight saves (such as turning tunnels off).
- R-56SP9 — Keep Settings and a dialog opened from Settings open together while the dialog awaits input or a fallible
  save.

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). Every product-rule (`CONTRACT/<part>.md`) and approval-gated rule (`R-7NVTN`) edit marked as
maintainer-approved below was approved verbatim by the maintainer on 2026-12-13.

#### 1. `R-NGDBY` in `crates/gui/farhelm-grid-model/CONTRACT.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Detail (crates/gui/farhelm-grid-model/CONTRACT.md): The recognizer is `src/paths.rs`; the order is the order in
  > which a line's links are offered. `text_links` applies the same web-address and path rules to one line of plain text
  > that has no cells (a directly integrated agent's transcript row): web addresses own their bytes first, and a line
  > past the length limit offers no paths.

- **Approved / planned new text:**

  > Detail (crates/gui/farhelm-grid-model/CONTRACT.md): The recognizer is `src/paths.rs`; the order is the order in
  > which a line's links are offered. `text_links` applies the same web-address and path rules to one line of plain text
  > that has no cells (a directly integrated agent's transcript row): web addresses own their bytes first, and a line
  > past the 8192 UTF-16 unit limit (R-1A6GH) is not linkified (offers neither web addresses nor paths).

#### 2. `R-14Z7Z` in `CONTRACT/open-url-and-tunnels.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary:
  >
  > - R-14Z7Z: Tunnel read, open and close failures show in a dismissible notice below the top row, even with no pill;
  >   refreshing the list does not dismiss an open or close failure.
  >
  > Detail:
  >
  > ### R-14Z7Z: Tunnel failures
  >
  > The notice adds no permanent row.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-14Z7Z: Tunnel read, close, and desktop-initiated open failures show in a dismissible notice below the top row,
  >   even with no pill; refreshing the list does not dismiss an open or close failure (approval-card post-approval
  >   failures go to the requesting `open-url` caller, R-WD0ER).
  >
  > Detail:
  >
  > ### R-14Z7Z: Tunnel failures
  >
  > The notice covers tunnel list reads, closes, and tunnel opens started from the desktop app (a terminal or a directly
  > integrated agent's transcript), and adds no permanent row. An approval card's Tunnel and open reports post-approval
  > tunnel or browser-opener failures back to the requesting `farhelm agent open-url` caller per R-WD0ER rather than in
  > the desktop session notice.

#### 3. `R-6D18Q` in `CONTRACT/open-url-and-tunnels.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary:
  >
  > - R-6D18Q: Link approval cards and tunneled loopback clicks never open a link from the window; the embedded helm
  >   opens it through the desktop's native opener (plain clicks on links in a terminal or transcript open directly from
  >   the app).
  >
  > Detail:
  >
  > ### R-6D18Q: The helm opens links
  >
  > An approval card's Open or Tunnel answer and a Cmd-click tunnel in a terminal or directly integrated agent's
  > transcript never open the link from the window: the request goes to the embedded helm, which opens the link (or the
  > rewritten tunnel URL) through the desktop's native opener. Plain clicks on links in a terminal or transcript open
  > directly from the desktop app through the native opener without going through the helm.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-6D18Q: Link approval cards and tunneled loopback clicks never open a link from the window; the embedded helm
  >   opens it through the desktop's native opener (plain clicks open directly from the app in transcripts, and in
  >   terminals when the terminal link-handling choice lets Farhelm open them, R-VSRPH).
  >
  > Detail:
  >
  > ### R-6D18Q: The helm opens links
  >
  > An approval card's Open or Tunnel answer and a Cmd-click tunnel in a terminal or directly integrated agent's
  > transcript never open the link from the window: the request goes to the embedded helm, which opens the link (or the
  > rewritten tunnel URL) through the desktop's native opener. Plain clicks on links open directly from the desktop app
  > through the native opener without going through the helm: always in a directly integrated agent's transcript
  > (R-Z6HX9, R-99F5K), and in a terminal when the terminal link-handling choice lets Farhelm open clicks rather than
  > passing them only to the program (R-VSRPH).

#### 4. `R-EAST9` in `CONTRACT/open-url-and-tunnels.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary:
  >
  > - R-EAST9: In the Mac app, a loopback link in a remote session's terminal or directly integrated agent's transcript
  >   offers Cmd-click to tunnel and open it; the hover names host and port, says a plain click opens on the Mac, and
  >   keeps any mismatch warning.
  >
  > Detail:
  >
  > ### R-EAST9: The Cmd-click tunnel offer
  >
  > The hover explains that a plain click still opens the link on the Mac, and preserves any OSC hyperlink mismatch
  > warning.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-EAST9: In the Mac app, a loopback link in a remote session's directly integrated agent transcript, or in a
  >   terminal when Farhelm handles terminal link clicks (R-VSRPH), offers Cmd-click to tunnel and open it; the hover
  >   names host and port, says a plain click opens on the Mac, and keeps any mismatch warning.
  >
  > Detail:
  >
  > ### R-EAST9: The Cmd-click tunnel offer
  >
  > The hover explains that a plain click still opens the link on the Mac, and preserves any OSC hyperlink mismatch
  > warning. In a terminal, the offer follows the terminal link-handling choice (R-VSRPH), so passing clicks only to the
  > program disables it; a directly integrated agent's transcript always handles link clicks directly (R-Z6HX9,
  > R-99F5K).

#### 5. `R-M5XPE` in `CONTRACT/file-links.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary:
  >
  > - R-M5XPE: A file transfer needs a press while the disclosure is painted and fully visible and a release on the same
  >   unchanged link; a redraw that changes the link text, or a cover observed at press or release, blocks it (details
  >   in detail; known gap: display-only surfaces, R-3EVZS).
  >
  > Detail:
  >
  > ### R-M5XPE: The press and release that authorize a transfer
  >
  > A click before the disclosure paints does nothing. To transfer or open the file, the user presses while that hover's
  > disclosure is painted and fully visible, then releases on the same link before the disclosure is replaced. The link
  > text must stay unchanged from hover. The press closes the card. A partial redraw that changes the link text
  > withdraws transfer and opening permission even if the terminal library retains its old target. A cover over the
  > disclosure from another Farhelm surface, such as an approval card or tunnel-error notice, blocks the click if
  > observed at press or release.

- **Approved / planned new text:**

  > Summary:
  >
  > - R-M5XPE: A file transfer needs a press while the disclosure is painted and fully visible and a release on the same
  >   unchanged link; a redraw that changes the link text, or a cover observed at press or release, blocks it (details
  >   in detail).
  >
  > Detail:
  >
  > ### R-M5XPE: The press and release that authorize a transfer
  >
  > A click before the disclosure paints does nothing. To transfer or open the file, the user presses while that hover's
  > disclosure is painted and fully visible, then releases on the same link before the disclosure is replaced. The link
  > text must stay unchanged from hover. The press closes the card. A partial redraw that changes the link text
  > withdraws transfer and opening permission even if the terminal library retains its old target. A cover over the
  > disclosure from another Farhelm surface, such as an approval card, a tunnel-error notice, or a display-only
  > indicator (quick-launch sequence pill, launch pill, keyboard-focus tooltip), blocks the click if observed at press
  > or release.

#### 6. `R-7RPY1` in `CONTRACT/terminal-links.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > - R-7RPY1: The hover discloses the target only while fully visible and uncovered; a click (or a Cmd-click tunnel
  >   open) without that is refused with an explanation (known gap: display-only surfaces, R-3EVZS).

- **Approved / planned new text:**

  > - R-7RPY1: The hover discloses the target only while fully visible and uncovered; a click (or a Cmd-click tunnel
  >   open) without that is refused with an explanation.

#### 7. `R-K8WN2` in `CONTRACT/keyboard-focus.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > The dialogs: the session launcher; Restart with; the dialogs that share the host and Settings installer; and the
  > session row and header Stop, Restart, Replace and Delete questions.

- **Approved / planned new text:**

  > The dialogs: the session launcher; Restart with; the dialogs that share the host and Settings installer; the session
  > row and header Stop, Restart, Replace and Delete questions; and the tunnel consent warning.

#### 8. `R-3EVZS` in `crates/gui/farhelm-gui/src/layers/CONTRACT.md`

- **Approval status:** Module/internal spec co-change (no separate maintainer rule approval required).
- **Current text:**

  > - R-3EVZS: Display-only surfaces over a link disclosure do not refuse the click (known gap against R-7RPY1 and
  >   R-M5XPE, which stay the intended behavior).
  >
  > ### R-3EVZS: Display-only surfaces do not cover links
  >
  > Display-only surfaces contribute no blocker to the disclosure hit test either.
  >
  > Known gap against R-7RPY1 and R-M5XPE (a cover from another Farhelm surface refuses the click; the product rules are
  > the intended behavior, R-STXSN): a display-only surface over the disclosure (the quick-launch sequence pill, the
  > launch pill, a keyboard-focus tooltip) does not refuse the click.

- **Approved / planned new text:**

  > Remove this rule and retire R-3EVZS in spec-lore/crates/gui/farhelm-gui/src/layers/HISTORY.md (retired: R-3EVZS);
  > display-only surface coverage is stated in R-PKRA3.

#### 9. `R-PKRA3` in `crates/gui/farhelm-gui/src/layers/CONTRACT.md`

- **Approval status:** Module/internal spec co-change (no separate maintainer rule approval required).
- **Current text:**

  > - R-PKRA3: A terminal link disclosure is covered when a later-drawn mouse-blocking hitbox overlaps it.
  >
  > ### R-PKRA3: The link-cover hit test
  >
  > Whether a terminal link's destination disclosure is covered is a hit test: the layer manager
  > (`layers::pointer_covers`) asks GPUI whether any mouse-blocking hitbox drawn after the disclosure overlaps its
  > rectangle, clipped to the covering hitbox's content mask. A pass-through popover contributes no blocker of its own.

- **Approved / planned new text:**

  > - R-PKRA3: A link disclosure is covered when a later-drawn mouse-blocking hitbox or a display-only surface painted
  >   above floating popovers (sequence pill, launch pill, tooltip) overlaps it; pass-through popovers do not count.
  >
  > ### R-PKRA3: The link-cover check
  >
  > Whether a terminal or direct-agent link disclosure is covered checks both later-drawn mouse-blocking hitboxes
  > (clipped to the covering hitbox's content mask) and the painted bounds of display-only surfaces drawn above floating
  > popovers (the quick-launch sequence pill, the launch pill, and tooltips), which remain display-only with no
  > mouse-blocking hitboxes (R-FQ0R9). Pass-through popovers contribute no blocker of their own, and the raised refusal
  > line stays off the disclosure (R-2B4KQ).

#### 10. `R-E8249` in `crates/gui/farhelm-gui/src/terminal/INTERNALS.md`

- **Approval status:** Module/internal spec co-change (no separate maintainer rule approval required).
- **Current text:**

  > - R-E8249: When a link has a display, a click is refused before any open or transfer if the display lies outside the
  >   content area or another Farhelm surface blocks pointer input over any part of it.
  >
  > Beyond R-M5XPE (file links) and R-7RPY1 (web links): The hover's display is the click's safeguard. A click is
  > refused before an open or transfer if the display lies outside the content area or another Farhelm surface blocks
  > pointer input over any part of it. A printed web link can open without a display (R-2VP7A).

- **Approved / planned new text:**

  > - R-E8249: When a link has a display, a click is refused before any open or transfer if the display lies outside the
  >   content area or another Farhelm surface (mouse-blocking or a display-only surface painted above popovers, R-PKRA3)
  >   covers any part of it.
  >
  > Beyond R-M5XPE (file links) and R-7RPY1 (web links): The hover's display is the click's safeguard. A click is
  > refused before an open or transfer if the display lies outside the content area or another Farhelm surface
  > (mouse-blocking or a display-only surface painted above popovers, R-PKRA3) covers any part of it. A printed web link
  > can open without a display (R-2VP7A).

#### 11. `R-NFHM0` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`

- **Approval status:** Module/internal spec co-change (no separate maintainer rule approval required).
- **Current text:**

  > - R-NFHM0: A row's links are the terminal recognizers' finds in its unescaped host stretches, located under the
  >   pointer through the drawn text's own layout; a path goes through the terminal's file links keyed by its row and
  >   range.
  >
  > [Detail includes:] The display opens by the pointer as a terminal's does; a display drawn over the pointer keeps the
  > hover rather than closing and reopening, and a click then lands on the display, never on the link under it. ... A
  > web address opens on click as printed. Beyond R-99F5K: ... The view stacks `tunnels::notice_line` under the links'
  > message line in the transcript's top overlay, which is not drawn while the surface is inert.

- **Approved / planned new text:**

  > - R-NFHM0: A row's links are recognized in its unescaped host text via drawn layout, with paths routed through the
  >   terminal's file links; drags, jitter or going inert cancel a press, a clamped self-covering display is held back
  >   like a terminal's (R-8CCXS), and a click without a visible disclosure is refused with an explanation raised above
  >   approval cards (details in detail).
  >
  > [Update detail in PR 01 to preserve upstream link-and-tunnel-consent PR 01's cross-style boundary text, hold back
  > clamped self-covering disclosures over a stationary pointer matching R-8CCXS/R-5V0FF, raise refusals above approval
  > cards per R-FV5SS/R-2B4KQ, suppress web disclosure after refusal until pointer moves off, coordinate file status
  > with web refusals, and re-probe/clear hover on scroll/tail-follow; in PR 04 qualify the web-link opening sentence
  > ("Subject to hover disclosure for remote loopback addresses (R-99F5K), a web address opens on click as printed.")
  > and trim internal helper-name inventory.]

#### 12. `R-99F5K` in `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`

- **Approval status:** Module/internal spec co-change (no separate maintainer rule approval required).
- **Current text:**

  > - R-99F5K: In the Mac app, a loopback address in a remote session's transcript shows the terminal's tunnel hover
  >   naming its host and port, an open hover taking new words when the tunnels are read again; once that hover has been
  >   visible, Cmd-click opens it through a localhost tunnel and any other click opens it on this Mac as printed; a
  >   failed tunnel read, open or close shows in the terminal's tunnel notice, not drawn while the surface is inert.

- **Approved / planned new text:**

  > - R-99F5K: In the Mac app, a loopback address in a remote session's transcript shows the terminal's tunnel hover
  >   naming its host and port, an open hover taking new words when the tunnels are read again; once that hover has been
  >   visible, Cmd-click opens it through a localhost tunnel and any other click opens it on this Mac as printed, while
  >   a click without a visible hover is refused with the terminal's explanation; a failed tunnel read, open or close
  >   shows in the terminal's tunnel notice, not drawn while the surface is inert.

#### 13. `R-CJBKS` in `crates/gui/farhelm-gui/src/approvals/INTERNALS.md`

- **Approval status:** Module/internal spec co-change (no separate maintainer rule approval required).
- **Current text:**

  > - R-CJBKS: The UI keeps an accepted tunnel warning's action claim until its consent save finishes, even if its
  >   source view retires; the existing source check then suppresses opening from that retired gesture.
  >
  > ### R-CJBKS: An accepted warning keeps its claim until consent is saved
  >
  > The warning's Allow closes it before the consent save comes back, and the claim of the press it answered lasts until
  > that save finishes, whether or not the view that asked is still there. Today that claim is the consent save itself,
  > under the preferences' operation key: a card's Tunnel and open asks no second warning while any preferences save is
  > out (`crates/gui/farhelm-gui/src/approvals/tunnel.rs`). When the save finishes, the opening runs only if its source
  > is still current: a card sends its answer only while its request still waits, and a Cmd-click in a terminal or a
  > directly integrated agent's transcript opens only while the session's tunnels view still exists
  > (`crates/gui/farhelm-gui/src/terminal/tunnels.rs`).

- **Approved / planned new text:**

  > - R-CJBKS: The tunnel warning stays open as a fallible centered prompt while its consent save runs, and the
  >   preferences operation key keeps its claim until the save finishes even if its subject retires early; a retired
  >   source or early close suppresses the follow-up open.
  >
  > ### R-CJBKS: An accepted warning keeps its claim until consent is saved
  >
  > The tunnel warning is a fallible centered prompt (R-GYPW2, R-VMEW7, R-X70QV): Allow keeps the warning open with
  > frozen answers until the consent save settles, showing any save failure inside the dialog with retry and closing on
  > success, or closing early if its subject retires or the UI resets (R-PT006). While that consent save is in flight
  > (including after an early close when its subject retired), the preferences operation key holds the claim so an
  > approval card's Tunnel and open asks no second warning while any preferences save is out. When the save succeeds,
  > the follow-up open runs only if the warning did not close early and its source is still current (a card's request
  > still waits, or the session's tunnels view still exists).

#### 14. `R-FV5SS` in `crates/gui/farhelm-gui/src/layers/CONTRACT.md`

- **Approval status:** Module/internal spec co-change (no separate maintainer rule approval required).
- **Current text:**

  > - R-FV5SS: A third slot raises the terminal's refused-link explanation above the approval cards.
  >
  > ### R-FV5SS: The refused-link explanation slot
  >
  > A third anchored slot (`layers::show_terminal_refusal`) puts the terminal's refused-link explanation above the
  > approval cards. The ordinary line's placeholder supplies its location and keeps room for a tunnel notice below. The
  > raised line takes no input. Moving the pointer off the link lowers the explanation, and a new terminal press clears
  > it.

- **Approved / planned new text:**

  > - R-FV5SS: A third slot raises a terminal's or direct-agent transcript's refused-link explanation above the approval
  >   cards.
  >
  > ### R-FV5SS: The refused-link explanation slot
  >
  > A third anchored slot (`layers::show_terminal_refusal`) puts a terminal's or direct-agent transcript's refused-link
  > explanation above the approval cards. The ordinary line's placeholder supplies its location and keeps room for a
  > tunnel notice below. The raised line takes no input. Moving the pointer off the link lowers the explanation, and a
  > new press in that surface clears it.

### Planning spec-compliance findings carried into execution

- PR 01: Update R-NGDBY detail in crates/gui/farhelm-grid-model/CONTRACT.md so plain-text text_links matches R-1A6GH by
  skipping both web-address and file-path linkification past 8,192 UTF-16 units (resolving the pre-existing intra-file
  disagreement between R-NGDBY and R-1A6GH).
- Goal file: List all five Shard 1 spec edits (R-NGDBY, R-14Z7Z, R-6D18Q, R-EAST9, R-M5XPE) explicitly in ## Spec
  compliance, and ensure PR 02 and PR 07 key retained tunnel failure state and host-name lookups by full entry-bound
  SessionRef / host entry UUID (R-VQKYV, R-B37QE) rather than bare ID or display name.
- PR 01 & PR 04: update R-NFHM0 in crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md for self-covering disclosure
  holdback (R-8CCXS parity), raised link refusals via layers::show_terminal_refusal (R-FV5SS/R-2B4KQ), post-refusal
  web-disclosure suppression, file-status coordination, scroll/tail-follow hover refresh, standalone summary (fixing
  summary-vs-detail rule defect), qualified web-link opening sentence, and trimmed helper inventory (preserving upstream
  link-and-tunnel-consent PR 01's cross-style boundary edit).
- PR 04: fix summary-vs-detail rule defect in R-99F5K (crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md) by adding
  the existing visible-disclosure refusal explanation obligation to its summary.
- PR 05: retire R-3EVZS in crates/gui/farhelm-gui/src/layers/CONTRACT.md and
  spec-lore/crates/gui/farhelm-gui/src/layers/HISTORY.md (retired: R-3EVZS), and add explicit co-updates (omitted from
  outcomes.md) to R-PKRA3 (layers/CONTRACT.md) and R-E8249 (terminal/INTERNALS.md) so both cover display-only surfaces
  painted above floating popovers (sequence pill, launch pill, tooltip) without adding mouse-blocking hitboxes (R-FQ0R9)
  while preserving rendered-frame mouse-down capture (R-5MHWF).
- PR 09: update R-CJBKS in crates/gui/farhelm-gui/src/approvals/INTERNALS.md for the fallible centered tunnel warning
  flow (R-GYPW2, R-VMEW7, R-X70QV, R-PT006, R-YC8V2), keeping the preferences-key claim when a subject retires mid-save
  and updating pinned tests accordingly.
- PR 01: Update crates/gui/farhelm-gui/src/layers/CONTRACT.md R-FV5SS (unlisted co-change) so the raised link-refusal
  slot covers both terminals and direct-agent transcripts.
- PR 01 / PR 04: Preserve the style-boundary edit to direct_agent/INTERNALS.md R-NFHM0 landed by dependency plan
  plans/queue/link-and-tunnel-consent.md PR 01 when applying PR 01 and PR 04's updates to R-NFHM0.
- PR 01 / PR 05: Manifest honesty — add "file-links", "open-url-and-tunnels", and "direct-agents" to implements in
  crates/gui/farhelm-gui/src/layers/CONTRACT.md.
- PR 02: Manifest honesty — add "open-url-and-tunnels" to implements in
  crates/gui/farhelm-gui/src/session_pane/CONTRACT.md.
- PR 05: Update crates/gui/farhelm-gui/src/layers/CONTRACT.md R-PKRA3 and
  crates/gui/farhelm-gui/src/terminal/INTERNALS.md R-E8249 (unlisted co-changes made stale when display-only overlays
  count as covering link disclosures).
- PR 07: Manifest honesty — add "hosts-connection" to implements in crates/gui/farhelm-gui/src/terminal/CONTRACT.md.
- PR 09: Include the third caller of terminal::tunnels::ask_consent — crates/gui/farhelm-gui/src/settings.rs and
  settings/tests.rs (a_refused_allow_leaves_the_switch_off_with_the_helms_words and
  a_close_waits_for_either_tunnel_save) — plus approvals/tunnel_tests.rs in PR 09's scope, update stale
  close-before-save comments, and add "crates/gui/farhelm-gui/src/terminal" to depends in
  crates/gui/farhelm-gui/src/settings/CONTRACT.md.
- Planning routing: Add crates/gui/farhelm-gui/src/settings.rs, crates/gui/farhelm-gui/src/settings/tests.rs,
  crates/gui/farhelm-gui/src/layers.rs, and crates/gui/farhelm-gui/src/layers/tooltip.rs to the plan's spec-for paths
  list (and optionally drop read-only helm/proto reference paths that inflated the routed total by 363.8 KB).

### Concern checklist answers

- **R-3BX7G (supervisor wire):** No. All nine PRs are GUI-only (plus farhelm-grid-model pure-Rust link scanning and spec
  text updates); no supervisor wire message, framing, hello, grid/direct-agent stream, or stored launch changes.
- **R-6D400 (terminal and agent host wire):** No. Neither terminal-host nor agent-host, nor client tags, hello
  negotiation, adoption, replay, snapshots, or checkpoints change.
- **R-RDJKN (release site and web):** No. No fetches from get.farhelm.io or farhelm.io and no feedback endpoint changes.
- **R-ZM4W8 (persisted state):** No. No SQLite schema, file format, state-directory layout, stored-data meaning, or
  preference default changes; all added GUI tracking (retained tunnel failures across session switches, display-only
  overlay bounds, occurrence-keyed disclosures, fallible consent dialog state) is transient in-memory UI-session state
  only.
- **R-QMPWJ (running sessions):** No. No session-held hook command lines, environment variables, agent CLI verbs, or
  installed paths are added, moved, or changed.
- **R-C5698 (installer and updater layout):** No. No installer, updater, uninstall, Mac bundle, or release-site layout
  changes.
- **Path-independent: wire/persisted format, defaults, or snapshot fixtures:** No. No wire message, protocol version,
  persisted row/file format, field default, or snapshot fixture changes; PR 03 narrows R-14Z7Z to match existing wire
  behavior without altering it.
- **Path-independent: restart and update survival:** No. PR 02 retains tunnel-open and failure state only across session
  switches within one UI session; nothing changes across helm, supervisor, or app restarts or updates.
- **Path-independent: installer/updater layout, Mac bundle, or release site:** No. No installer, updater, Mac bundle, or
  release-site artifacts or layouts change.
- **Path-independent: taught CLI surface or agent terminal:** No. No taught agent CLI commands, flags, outputs, or PTY
  terminal input/output change.
- **Path-independent: outbound connections, credential flows, trust decisions, or destructive actions:** Yes
  (trust-decision safeguards and UX only; no new outbound connection, credential flow, or destructive action). PR 01, PR
  05, PR 07, PR 08, and PR 09 tighten link-disclosure cover/refusal safeguards, host-alias display accuracy, and
  fallible tunnel-consent confirmation. Routed by planned paths and --part commands except settings.rs /
  settings/INTERNALS.md (caught by caller audit; fixed by adding terminal to settings/CONTRACT.md depends and adding
  file-links, open-url-and-tunnels, direct-agents to layers/CONTRACT.md implements).
- **Path-independent: per-harness or per-provider branches outside AGENTS.md Code rules:** No. All planned code operates
  on harness- and provider-agnostic grid-model, direct-agent transcript, layer-manager, and terminal-tunnel paths.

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
