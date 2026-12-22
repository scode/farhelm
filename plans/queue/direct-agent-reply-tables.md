# Render Markdown tables in direct agent replies

## Goal and settled scope

The reported reply already contained a Markdown table. The summary wrapped under the date, so you couldn't scan the
column of plan names or tell which PRs belonged to which plan. Keep comparisons in columns at every width, including the
minimum window. The maintainer asked to “let all columns move together for now” and “still feel like you're scrolling
the main view”. Never fall back to stacked records. Try sticking just the column headings. Leave them inline if sticking
gets in the way. Defer Copy Markdown, including the question of exporting hidden destinations. Keep that later idea in
the effort.

Run after `direct-agent-command-folding` and `direct-agent-pinned-spinner` land. Check their actual result first and
preserve it. The visual references are the [approved interaction](https://snippets.scode.org/s/reply-tables/) and
[width study](https://snippets.scode.org/s/table-widths/). Use their transcript, without demo controls. See
`efforts/direct-agent-experience.md`, “Tables in replies” for prototype findings. This goal stands on its own.

Work in the Rust desktop renderer only. Use the assistant reply text already delivered through the documented
[ACP content blocks](https://agentclientprotocol.com/protocol/v1/content). Add no harness dependency. The same
displayable reply from a future [Codex app-server](https://developers.openai.com/codex/app-server/) or
[Claude Agent SDK](https://code.claude.com/docs/en/agent-sdk/typescript) adapter should work without changes. None of
this infers message identity or permission to show withheld content. No provider switches, agent instructions, tools,
summaries, new persistence, protocol or PTY changes. Never read child history or vendor internals.

## Implementation outline and acceptance

These are suggested cuts inside one stack. Keep supporting changes independently testable. Activate the grid only with
its input, copy and link safeguards in place. Make each listed spec edit alongside the behavior it describes. Preserve
the existing specs outside those narrow additions.

1. **Recognize a block in a reply.** Work in `crates/gui/farhelm-gui/src/direct_agent`, alongside `transcript.rs`'s
   `reply_into`. Reuse fence, quote and inline handling. A small scanner keeps surplus cells and the source offsets
   needed by links without a second Markdown engine. Recognize
   [GFM-style](https://github.github.com/gfm/#tables-extension) headers with a structural pipe and a matching delimiter
   line (same cell count, one or more hyphens per cell with optional alignment colons). Accept optional outside pipes,
   including one-column tables. Require pipes on the delimiter too. Honor left, center and right. Trim only ASCII space
   as padding. Split on pipes preceded by an even run of backslashes. Decode escaped pipes once even in inline code,
   retaining source byte spans. Keep targets literal where decoding would change their meaning. Stay at the same quote
   depth and outside fences. Exclude indented code, list starts and competing block starts. Leave unrecognized syntax on
   today's path. No HTML interpretation.

   Start only on a complete pair. End on a blank, a new block or a completed pipe-free line and process it normally.
   Show missing trailing cells as empty. Keep an overfull line literal, escaped and unshifted across the pane, then
   continue the same grid. Never merge across distinct reply blocks, a tool or a history gap. Exclude all other kinds of
   output including permission details. Show unconfirmed syntax and the growing tail as it arrives, promoting the header
   when the delimiter completes. Reconsider partial text on append. At a known end including interruption process a last
   unterminated line once. Keep ambiguous tails visible when the end is unknown. A snapshot boundary alone proves no
   end.

2. **Fit columns.** Give each header and body row one logical transcript row with shared table geometry. Use a stable
   occurrence in the retained reply plus source position, never text alone or a list index for table identity. Keep
   horizontal state per occurrence only while retained. Measure the actual shaped, escaped, styled text under the
   terminal font after reserving the reply gutter, a stable age slot and spacing. Use the two-cell status gutter and one
   mark and age per reply as today. Use bold headings, a thin rule and subtle row separation in the terminal palette.
   Keep cells top aligned, without boxes. Use the largest wrapped height per row.

   Start with the width study's defaults. Sample the header and first three complete valid body rows only, in their
   collapsed spelling. Bound sizing work too (try a 4 KiB grapheme-safe prefix per sampled cell and 256 monospace
   advances per natural width). Never cap displayed values this way. Allow a space on either side. Reserve at least six
   cells per column, twelve if no sampled value. Protect short dates and counts. Try a whole short item for comma lists,
   twelve cells for a long token, twenty for prose, limited by natural width. Distribute spare advances in a fixed
   repeating sequence up to natural sizes, two for prose per one elsewhere. Stop at natural fit. Below minimum fit pan
   locally. Wrap words, lists between items and paths or identifiers at separators first, then whole graphemes. Let a
   single wider grapheme fit by widening the shared track if necessary, with local overflow. Freeze sample statistics
   after row three. No late widening for long values, partial rows, age ticks, disclosure or end alone. Reallocate for
   pane or font changes, clamping X. Defer sample changes during a drag. Check sealed and replayed geometry agree for
   the same retained text.

3. **Keep one vertical viewport.** Extend `view.rs` and the existing component scroll stop and scrollbar in
   `src/components` just enough for these callers. Reuse thumb geometry and drag behavior where applicable. Nested GPUI
   overflow moved both axes in the prototype. Keep the transcript as sole Y owner, clip rows locally and translate their
   cells by a shared X. Put directional cues outside the ink and a draggable thumb along the bottom of the visible table
   portion even halfway down. Keep the last line reachable. Don't enlarge the pane or pan the whole window.

   Over overflow handle deliberate X (try absolute X greater than 1.5 times absolute Y) and Shift+wheel, converting only
   once when the platform hasn't. Consume those locally even at either limit, dropping minor Y. Ordinary or ambiguous
   vertical input over header, rows and rail must scroll exactly like prose with no X drift. Preserve existing behavior
   outside overflow. Keep residual X from moving adjacent tables or becoming Y. If needed remember only horizontal
   ownership across a burst, resetting on a new gesture, pointer move, vertical turn, expiry or disappearance. Don't
   require gesture phases. Use the GPUI executor clock. Never trap vertical motion or move focus on a wheel event.

   Try `scroll_stop_on` with the transcript handle and local Left and Right handling. Give the rail and meaningful cues
   hover help. Use a named region stop for each overflowing table with shared focus handling, inset ring and plain Mac
   Tab reach. Only its unmodified Left and Right pan it. Up, Down, Page Up/Down, Space, Home and End scroll the
   transcript. Other sideways stops keep their behavior. Use an ordinary labelled, helped Copy table button outside the
   scrolling cells once the block is complete. Keep normal button keys. Put table stops and controls in reading order
   before Transcript in forward Tab order so the existing Shift+Tab route from the editor and Shift+PageUp/Down still
   work. Preserve approval, slash, voice and editor key ownership. Never grab focus on arrival. Reveal controls
   minimally on keyboard and programmatic focus only. If a focused table stop disappears return to Transcript through
   the focus coordinator only if still applicable. No inert controls in the tab order. Give assistive technology one
   header and escaped values in reading order with column context, including offscreen cells.

4. **Wire the real rows and interactions.** Preserve explicit following, clamps, trim accounting and the new-lines pill.
   Reuse `SinceDraw::survivor`'s within-item ranges, falling forward if a delimiter disappears. Cover resize and font
   changes even when pointer equality skips content updates. Keep the first surviving readable row below a stuck header
   at the same pixel inset across reflow when possible. Follow the bottom on growth only when following. Pan never
   resumes following. Reclassification, removing delimiter ink, wraps and sticking aren't new output. Reuse unchanged
   sentences and link results through `refresh_rows`. Separate geometry invalidation from content. Keep sparse rows
   sparse through height calculation, drawing and copying. Avoid a row by column product for missing cells. Check cost
   before adding any new virtualization.

   Keep `links.rs`, the host text and sentence builders, printed-target recognizer, length limits on the original line,
   escape adjacency, hover, tunnel and file checks. Match inside each cell only. Do not turn a fragment, an altered
   address or an escape into a link. A differing label or shortened path opens the full logical line in place, revealing
   targets in their respective cells with the usual toggle and fold lifetime (identical lines still share disclosures).
   Keep full accessible targets even when closed. File URIs stay inert. Use the actual clipped painted text probes. Only
   a wholly shown target may act. Make long targets reachable by wrapping. Preserve required visible disclosures and
   refusal behavior. Invalidate stale hits, checks and presses on pan, translation or reflow. Require fresh pointer
   motion before acting on a link moved under it by table layout or panning. Preserve normal hover refresh after
   vertical scroll. Require one undisturbed press/release on the same target. A drag never opens anything.

   Keep whole-row selection, including across appends below it. Retain existing reset and editor precedence rules.
   Ordinary copy includes the full selected rows across offscreen columns with usual stat and visible time. Copy table
   uses all retained rows including headings without metadata. Share one displayed-row formatter. Prefer formatting on
   demand over rebuilding clipboard strings each frame. Both use tracked clipboard writes and displayed escaped values,
   tabs between explicit cells and one newline between rows. Preserve interior and explicit empty cells. Omit implicit
   trailing cells, padding, rules, syntax and soft wraps. Keep embedded controls including tabs visibly escaped. A
   malformed surplus line copies as one literal line. No hidden destinations, raw Markdown, spreadsheet transformations
   or promises of safe spreadsheet execution.

5. **Try sticky headings last.** Keep it only with the evidence below. Keep one logical header. Once its top reaches the
   transcript top let the table end push it off with the last row. Reserve no additional height and never repeat the
   reply mark, age or copy control. Skip sticking if little body would remain (try a quarter of viewport height as the
   header limit). Use the same clipped rectangle for drawing, input and avoiding covered links, including partial
   push-off. Keep this inside the transcript, below existing app layers. No second selection or accessible copy. If
   parity or hit safety fails or can't be demonstrated, ship ordinary headings and record why. Remove only this TODO in
   the last code PR.

## Evidence

- Test all UTF-8 character split points of small representative inputs including partial delimiters, escaped pipes,
  code, links, quote changes, shell pipelines, malformed rows, cancellation and final lines without a newline. Compare
  live, sealed, reattached and cut history. Check appends, trims, selection invalidation, pill counts, independent
  identical tables, a late outlier and resizing through the overflow threshold.
- Use the real GPUI text system for wrapping, emphasis, combining marks, CJK, emoji, misleading controls and long paths.
  Check actual clipboard output, keyboard order and region names, editor selection, help, link disclosure, occlusion,
  stale pointer and drag behavior. Exercise copy while a file copy is pending. Include a sparse 512-column, 2,000-row
  case and a realistic long stream. Measure layout and scroll cost on an optimized build and check retained allocations
  or work counts for dense expansion.
- With a simulated agent capture the original and final desktop panes alongside the references at normal size and
  720×560 with sidebar, including larger text, natural fit, wrapped fit and both edges of overflow. Recreate 15 dated
  plan rows with four PR links in one cell, inline code, italic notes, intro and closing prose. Inspect tracking across
  wrapped rows, contrast, clipping, controls, activity and approvals. Ask reviewers to inspect the renders. Fix
  discrepancies without intermediate sign-off.
- Record a continuous scroll down and back across two tall tables separated by prose. Compare per-event transcript
  offsets with equal-height plain rows and sticking off/on, over header, cells and thumb at nonzero X and both limits.
  Include decaying deltas, drift, reversal, axis changes, Shift already converted, vertical keys, resize, drag
  selection, tall headings and push-off. No jump, pause, duplicate, covered action or movement of the neighboring table.
  Exercise the actual renderer with synthetic input. Report unavailable physical trackpad and Mac checks separately
  without claiming hardware coverage. No live installation or real vendor turns.

## Running this goal

First confirm the nearest Git worktree or jj workspace containing the executing session's working directory has a remote
for `github.com/scode/farhelm` (SSH or HTTPS, optional .git, including a worktree's .git file). If it doesn't, stop
before writing anything, including the log. Report that this needs a Farhelm checkout. Don't try an enclosing checkout.
All repo paths are relative to that root.

Follow `plans/AGENTS.md` and `plans/.agents/executing.md`, “Executing one plan”, including the claim, records and
closing rules. After claiming, resolve the absolute path to `log.md` in the directory printed by
`cargo xtask records path plan/direct-agent-reply-tables` per `plans/.agents/outside-files.md`. Invoke
`agent-resumeable` on that path. Missing log means fresh start. Otherwise read it all, reconcile against the queue,
Decisions, VCS and open PRs and resume per step 7. Record major choices as DECISION with alternatives as you go.

### Watchdog

Immediately after the resume protocol, before delegating, run the watchdog from `scode-build-goal` (resolve its sibling
`scripts/watchdog` with `realpath`). Put `farhelm-plan-direct-agent-reply-tables-watchdog.json` in the parent of the
executing checkout per “Placing the files”, outside records. Use `--status` with that resolved file on every command.
Record paths, delivery method and handles in the log and carry live state through handoffs. Reconcile old monitors
first. Stop an existing fresh sampler by recorded handles or its verified status pid before starting your own. Ignore
unrelated callbacks.

- Verify delivery each session on fresh throwaway scratch status files at `--interval 5`. Prove
  `sample --synthetic-alert` reports ALERT, killing a sample by its own recorded pid reports exit and `--stall-after 2`
  with observer first reports STALE within two intervals of the missed sample. Stop the probes.
- Run `observe` before `sample`, every 60 seconds, one `--path` each for checkout, home, system temporary directory,
  status directory and own scratch. Restart with additional worktrees and build directories on other filesystems. Keep
  defaults. Disk alerts below 5 GiB (quarter capacity below 20 GiB) or both below 10% and 20 GiB. Memory including
  cgroups alerts below both 10% and 4 GiB. Expect another warning per quarter lost and one recovery.
- Claude Code uses paired 30-minute Monitors. React to every line. Re-arm both on expiry or restart, observer first,
  then check. An exit is a failure. Interactive Codex uses separate `skillette-codex-wake-on-exit` runs for
  `observe --exit-on-event` then sample. Callbacks arrive at turn boundaries. Acknowledge observer exit 10 and re-arm.
  For stale heartbeat stop the owned sampler via its handle, inspect stdout for missed alerts and restart it too. Use
  the same mechanisms for verification. If unavailable (including disconnected execution) or unverified, log it and run
  a plain background sampler with boundary checks. No polling or longer interval.
- Run `check` on start, re-arm, before each workload and at boundaries including returns, PRs and handoffs. ALERT, WORSE
  or shortage pauses launches. Reclaim owned gated worktrees and build caches or wait for or stop the responsible owned
  delegate. STALE, ERROR, dead monitor, missing Deno or unreadable source also pause launches. Restore monitoring,
  stopping a hung writer first. Log unresolved shortages, repeated early death or persistent unreadability as blockers
  and wait until the next natural boundary to retry. Resume only on passing check, including after FRESH or RECOVERED.
  Stop owned monitors at close via TaskStop, wake-on-exit stop or owned background handle.

### Scope and review

Use the planning system's no-workhorse mode. Never load, invoke or follow `scode-galaxy-brain` or `scode-model-routing`.
If already active resolve the conflict before dependent work through the block procedure. Never hand your own units to a
weaker model or lower effort. Consider same-model, same-effort delegates where faster without quality loss, with
separate workspaces for concurrent writers. Own integration and every PR. Use native agents or `scode-harness-shellout`
where a required model isn't native. The specific reviews below and those in `plans/AGENTS.md`, “Sub-agents this file
requires”, are exempt and keep their required models.

Before a substantial departure, new duplication or generalization, or another round of repeated repairs, reassess scope
with a fresh agent at your model and effort. Supply request, decisions, outline, diff, proposed change, need, rejected
simpler alternative and private findings path. Reuse a suitable review checkpoint. Give this charter in full.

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

Keep delegates within the outline. Have them report dependencies, checks and incomplete work at handoff before adding
unapproved mechanisms. Remove unnecessary complexity. Decide and log routine choices within scope including close reuse
calls after reassessment. If scope shrinks remove excluded code and gates. Never ask in chat, even optionally. For
material expansion, weakened guarantees or missing required behavior without an agreed fallback, continue independent
work then block per step 10. A review or log entry grants no approval. Keep minor reversible choices for later in the
report, especially width thresholds, heading height and pan sensitivity.

Build a linear `jjstack` stack of small reviewable draft PRs on `main@origin` or this plan's own resumed PRs only per
step 6. Stay on that base. Use `plan/direct-agent-reply-tables/<nn>-<short-name>`. Restructure corrections into the
owning PR even across resumes. Follow root `AGENTS.md` for commits, fragments, documentation and validation. Check claim
and push records before each push per step 9. Never publish as ready, merge, edit plans by hand, edit website docs pages
or change docs-shot specs.

Before finishing each PR require one independent fresh-context **Opus high** agent. Supply the executing checkout root,
exact range, named private findings file, acceptance criteria and this charter. Review correctness (bugs, missed cases,
invariants and goal), design fit and simpler alternatives, idiomatic code and rendered results where applicable. Write
findings to the named file in descending severity with file, quoted code, defect and smallest fix. Edit nothing else and
touch no VCS state. Supply the full test-authoring checklist for tests. Address findings before moving on.

Done when the open stack satisfies all acceptance criteria and latest Decisions, every PR has passed review and the TODO
is gone. Follow steps 11 and 12 for final checks including the holistic text review where applicable, reporting,
delivery and close. Leave the effort brief, Status, direction, prior decisions, review section and new TODOs to plan
review. Report what you learned, where to see comparisons and how much to tackle next or why to stop. Don't start Codex
work.

## Effort

`efforts/direct-agent-experience.md`

## Spec compliance

Follow `plans/.agents/executing.md`, “Executing one plan”, steps 8 and 11 and `.agents/spec-compliance-review.md`,
“Repeating a review”. An unlisted change requiring the maintainer is a block without a covering decision. Verified local
text and spec corrections don't restart ordinary code review, scope reassessment or unaffected runtime checks.

### Must honor

- INTERNALS.md R-QDBET R-5HAG9 R-K9N6P R-48XTJ R-KT45S, crates/INTERNALS.md R-C3KTG R-07KG1 R-N5DRS R-47XMQ, global
  R-B9WN9 R-BN9KY R-569FE R-CZJE4 R-S4PS3. “Rust desktop renderer only” and “No provider switches” preserve interfaces,
  trust, PTYs and layering. R-WT484 R-8YPZK R-973H7 apply if adapting source. “A small scanner” needs no copied code.
- INTERNALS.md R-SMCM7 R-F64VS R-4DGJ9. “preserve it” requires reconciling landed predecessors before execution. No
  prior decisions reversed.
- CONTRACT/direct-agents.md R-P2FZ3 R-3WY57 R-Q52B9 R-TVR0D R-0HQSX R-VVYHG R-N40W8 R-QHC43, direct_agent/CONTRACT.md
  R-XJGTX R-F20D9, direct_agent/INTERNALS.md R-W4Y0S R-40VYY R-K1HWE. “one mark and age per reply”, “identical lines
  still share disclosures”, “Preserve approval, slash, voice and editor key ownership” keep presentation, timing, exact
  requests, folds, history cuts and closed surfaces. Proto direct_agent R-MG4R6 R-6A50T “A snapshot boundary alone
  proves no end.”
- CONTRACT/security.md R-07RYQ, components/CONTRACT.md R-7KPFS R-BHA03 R-3K9DF R-V21EK R-N9C6S R-95RYK. “host text and
  sentence builders” for escaped, isolated text including accessible names. Keep original plain stretches.
- CONTRACT/keyboard-focus.md R-RBT5F R-S0XCJ R-QTNR6 R-9K1CK R-2J825 R-1AA63 R-GF2M4 R-Y35VV R-1Q5TH R-W4PPP R-A06TZ
  R-HHRNV R-R6TZG, focus/CONTRACT.md R-RW94D R-QA2VK R-7XZJY R-RQADB R-J71VR R-GTEKC R-MGT79 R-4XB1H R-8GH0R, components
  R-KNSJK R-PQ114 R-Q56DY R-N004A R-4QMTF R-8AQQD. “shared focus handling” and “Never grab focus on arrival” keep named
  stops, keyboard reach, minimal reveal and control keys.
- CONTRACT/desktop-chrome-and-ui.md R-VZAZZ R-M5CSB R-2PSBB R-G530C R-XJFST R-SWD0C R-8SP9C R-A373P R-3WZ1J R-4J7VJ
  R-7WYCK R-QTZK0, components R-NJES0 R-CEG08 R-QM4AY R-7KSHE R-ZXHK1 and components/INTERNALS.md R-0VW7F. “ordinary
  labelled, helped Copy table button” and “720×560 with sidebar” require standard activation, help also for thumb, theme
  tokens, golden coverage and 320 px floor. Ignore child-consumed presses.
- CONTRACT/helm-connection.md R-G9KB0 R-YT23K R-QH32R R-KD04V, layers/CONTRACT.md R-8JZA6 R-AXZPT R-FF25S R-GXHZE
  R-3G09N R-GZTRS R-PKRA3 R-FV5SS R-2B4KQ. “below existing app layers” and “actual clipped painted text probes” preserve
  shown-frame targets, occlusion, refusal placement and ephemeral state.
- CONTRACT/file-links.md R-57YR9 R-F53V8 R-HDDB6 R-M5XPE R-FAJVX R-Y1J1E, terminal-links R-Y6G4A R-2VP7A R-7RPY1
  R-5V0FF, open-url-and-tunnels R-EAST9 R-47Y29 R-Z0J91, terminal/CONTRACT.md R-SZ05K R-8CCXS, direct_agent R-99F5K,
  grid-model R-1A6GH R-NGDBY R-2F1VQ R-E1B0S R-D3RVW. “Preserve required visible disclosures and refusal behavior” keeps
  whole original length limits, matching, host checks, primary gesture, destination at press and consent.
- CONTRACT/global.md R-KJ5VF R-0GZCQ, terminal-links R-3FK26 R-4YZ96, file-links R-1JGRX, components R-KB6F9. “tracked
  clipboard writes” keep newer-copy priority, consistent shortcuts, responsiveness and best-effort clipboard.
- crates/gui/INTERNALS.md R-1CA9Z R-T2TN6 R-4K6V3 R-8MRC4 R-G645K, farhelm-gui/INTERNALS.md R-F8C4B R-6A4K7 R-SAMRN
  R-44AXK R-A9CWW R-C65ZF, components R-2HHWP R-7SK9F R-S3PJN R-6JJR1. “stable occurrence”, “Use the GPUI executor
  clock”, “Measure the actual shaped” imply domain IDs, shared owners, no private timers, no callback panics, computed
  fixed tracks and shrinkable containers.
- farhelm-gui/INTERNALS.md R-N05K3 R-CFZV1 R-T7BJX R-9CBSD R-RQX27 R-VE9DD R-HSMRA R-5P4TJ. “real GPUI text system”,
  “optimized build”, “simulated agent” keep activated in-process seeded tests, frame-before-query, injected inputs and
  real app via bridge for end-to-end checks.

- Keep session pane capture for wheel and presses under R-0Y33Y and R-11XY6.

### Must change

Make each edit below in the PR that first changes the corresponding behavior. These are the affected clauses only. Keep
other obligations and exceptions intact, including approval scrolling and terminal behavior. All nine amendments and the
new promise follow directly from the settled table behavior. None requires separate approval. Reconcile with the landed
command and spinner wording before editing.

- CONTRACT/direct-agents.md R-Z6HX9. “Copying gives what the surface shows, except that a folded row cut at the pane's
  edge copies its whole line with long paths still shortened.” Append to summary and detail, preserving that exception.
  “In a table, copy the displayed spelling across all columns, including those outside the viewport. Separate explicit
  cells with tabs and rows with newlines. Keep explicit empties, omit implicit trailing cells, syntax, padding and
  wraps, and copy a surplus line as one escaped literal line. Selection keeps stats and visible times. Copy table takes
  the completed table including headings without reply metadata. Neither includes a destination hidden behind a closed
  label.” Add “Only fully visible table targets act. A link moved under the pointer by table layout or panning waits for
  pointer movement too.” Apply this to detail's toggle proviso as well. The effort's Input and copy plus the prior
  escaped-copy and disclosure decisions govern. No broader change to link permission.
- crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md R-67S0N. “its tabs expanded” conflicts with “Keep embedded
  controls including tabs visibly escaped.” Replace final sentence of first detail paragraph with “Split agent text at
  layout line breaks. Expand layout tabs outside tables. In table content, including literal surplus lines, show tabs as
  visible escapes.” Add “Table content escapes tabs too.” to summary. R-07RYQ stays intact.
- crates/gui/farhelm-gui/src/components/CONTRACT.md R-2ZY9Q. “its other scroll keys move it sideways” conflicts with
  “Up, Down, Page Up/Down, Space, Home and End scroll the transcript.” Append to summary and qualify this detail
  sentence with “Only a reply table splits axes. Unmodified Left and Right pan it and the other scroll keys scroll its
  transcript.” R-W4PPP remains intact.
- `components/CONTRACT.md` R-0X2W3. “the terminal's Scrollbar” no longer exhausts “a draggable thumb”. Keep summary if
  extending Scrollbar. Replace that detail example with “Scrollbar, whose owner offers keyboard scrolling through the
  terminal's Shift+PageUp/PageDown or a reply table's Left and Right.” The existing pointer-control exemption applies.
- crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md R-7Q1B1. “The transcript, the text of a permission request and
  the upload strip hold nothing focusable” conflicts with “before Transcript in forward Tab order”. Replace opening
  through “whichever has focus” with “Permission details and the upload strip have no focusable content. Keep the named
  Transcript stop even with controls inside. In forward Tab order put table controls in reading order before Transcript,
  with a named stop for each overflowing table (R-2ZY9Q) and a Copy table button for each complete table. Reveal
  keyboard focus clear of sticky content. Return to Transcript if the focused table control disappears and the surface
  still owns focus. Omit these stops and controls while inert.” Add the table order, recovery and split axis reference
  to summary. Preserve intervening editor stops.
- `direct_agent/INTERNALS.md` R-Q76YA. “first surviving row at or below the top of the viewport” vs “below a stuck
  header”. Qualify anchor and count in summary and detail. “Through table reflow keep the first surviving readable
  logical row below any pinned heading at its pixel inset where possible. Count logical rows within a reply separately.
  Reclassification, delimiter removal, wrapping and sticking are not new output. Panning never sets following.” Keep
  existing clamps, gaps and snapshot accounting.
- `direct_agent/INTERNALS.md` R-9AFFA. “only its last row's sentence is built” and “the view adds no notify of its own”
  vs “promoting the header” and “translate their cells by a shared X.” Replace the cache paragraph's first four
  sentences, retaining the selection rule. “Model changes bump the row generation. Reuse sentences and link targets for
  unchanged entries at the same index. A completed delimiter can also change the preceding row. Recompute geometry
  separately from content. Panning redraws without rebuilding row content. Keep sparse rows sparse and retire horizontal
  state with its table occurrence.” Append the last three sentences to summary. Existing bounds and R-6A4K7 govern.
- `direct_agent/INTERNALS.md` R-NZ6AQ. “each selected row's sentence” vs “one logical transcript row” with multiple
  cells. Add to summary and detail “Use R-Z6HX9's table spelling across all cells, including offscreen ones. Selection
  keeps the usual metadata. Copy table writes the complete retained table including headings without metadata through
  the same tracked writer. Neither reflow nor an append below the selection changes it.” Detail uses shown_text per
  explicit cell, keeping ordinary reset and editor priority.
- `direct_agent/INTERNALS.md` R-NFHM0. “one that moved under the pointer gains them unless opening or closing a line or
  a tool call's drawer put it there” vs “Require fresh pointer motion”. Append to summary and qualify both detail hold
  passages and the unchanged-link retention clause. “Within tables recognize across styles only inside one cell,
  applying length limits to the original line. Never link an altered target or fragment. Use clipped painted probes and
  require the whole target in view. Discard stale hits, checks and presses on pan or reflow. Apply the toggle hold to
  links moved under the pointer by table layout or pan, keeping ordinary vertical scroll hover refresh.” Preserve the
  existing whole-line disclosure fold, refusal and consent rules.

- CONTRACT/direct-agents.md, no current table rule. Proposed summary and detail core “Only assistant replies render pipe
  tables. Require a complete matching header and delimiter in one quote context outside code, never joining across
  blocks or gaps. Keep streaming tails visible, absent trailing values empty and surplus rows literal. A completed
  pipe-free line ends the table. Keep aligned columns at every width, wrapping within cells first. Pan all columns
  together per table by deliberate horizontal gesture, Shift+wheel, draggable scrollbar or keyboard. Show where more
  remains. Vertical input always scrolls the transcript as over prose, even over the rail. Never transfer horizontal
  momentum. Keep one accessible and selectable header, with values in reading order and column context. If pinned, it
  yields to the table end without taking space, hiding actions or changing motion.” Cite R-Z6HX9 for copy. Record only
  directly confirmed choices in spec-lore/HISTORY.md citing the new ID after allocation, including all columns together
  and uninterrupted main scrolling.

### Concern checks

- R-3BX7G no, unchanged events and fixtures.
- R-6D400 no, no host frame, adoption or checkpoint interpretation change.
- R-RDJKN no, no site or feedback change.
- R-ZM4W8 no, offsets die with retained view, no restart state or stored default.
- R-QMPWJ no, same resumed inputs accepted and no path removed.
- R-C5698 no, no installer, bundle, publishing or updater change.
- CLI and agent terminal no, renderer only. No outbound connection, credential, trust, destructive action, harness or
  provider branch. Existing link authorizations remain in force.

The shared scroll control contract changes as listed. No new public interface, message, schema, migration, fixture
format or cross-version requirement. The existing module declarations and website mappings cover the work.

## Release note

No release note now; ask during the release.
