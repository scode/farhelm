# Fix experimental agent labels, tooltips, and model dropdown UX

- Repository: `scode/farhelm` (the checkout the executing session runs in; every repository path below is
  repo-relative).
- Plan slug: `experimental-agent-labels`
- Dependencies: none.

## The goal

Execute the 7 triaged review-feedback outcome(s) listed below from `TRIAGE_OUTCOMES.md` in accordance with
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

1. PR 01 (`plan/experimental-agent-labels/01-experimental-label-rule`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-experimental-label-rule.md` (`review_feedback_queue/trailing-experimental-label-rule.md`)
2. PR 02 (`plan/experimental-agent-labels/02-experimental-selected-color`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-experimental-selected-color.md` (`review_feedback_queue/trailing-experimental-selected-color.md`)
3. PR 03 (`plan/experimental-agent-labels/03-experimental-results-clipped`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-experimental-results-clipped.md` (`review_feedback_queue/trailing-experimental-results-clipped.md`)
4. PR 04 (`plan/experimental-agent-labels/04-experimental-recents-direction`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-experimental-recents-direction.md` (`review_feedback_queue/trailing-experimental-recents-direction.md`)
5. PR 05 (`plan/experimental-agent-labels/05-experimental-show-all-index`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-experimental-show-all-index.md` (`review_feedback_queue/trailing-experimental-show-all-index.md`)
6. PR 06 (`plan/experimental-agent-labels/06-experimental-model-accessibility`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-experimental-model-accessibility.md`
   (`review_feedback_queue/trailing-experimental-model-accessibility.md`)
7. PR 07 (`plan/experimental-agent-labels/07-experimental-slot-tooltip`): `TRIAGE_OUTCOMES.md` heading
   `## trailing-experimental-slot-tooltip.md` (`review_feedback_queue/trailing-experimental-slot-tooltip.md`)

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
- **Approved product-rule and approval-gated rule edits:** Maintainer approved all 2 proposed rule edit(s) recorded in
  `## Spec compliance` verbatim as shown on the planning questions page.

### Plan-specific settled design and scope decisions (maintainer submission, 2026-12-13)

- **In launcher search results, if a row disappears between mouse-down and mouse-up across a redraw, should the click
  silently drop?** Settled choice: Silently drop mid-click removal across a redraw via stable row identity (matches
  empty-pane templates, no custom mouse tracking) Context: Giving each search row a stable identity stops a click on a
  removed template from accidentally activating whatever replaced it in that slot. If the row vanished before redraw,
  the existing stale-choice notice still shows; if a redraw happened mid-click, stable row identity silently drops the
  release with zero extra tracking.
- **Should fixing right-to-left text isolation in recent setup summaries also cover the one sibling summary helper in
  the session list?** Settled choice: Fix the shared helper and update its one session-list caller too (3 lines, avoids
  duplicate formatting logic) Context: The same text-concatenation bug (mixing saved settings text with app words
  without directional isolation) appears in one additional launcher detail view and one 3-line caller in the session
  list.

### Settled triage outcomes (verbatim from `TRIAGE_OUTCOMES.md`)

The entries below preserve the maintainer's triage decisions and completion criteria verbatim so the executor and
independent reviewers can check every implementation choice against the original record.

#### PR 01: `trailing-experimental-label-rule.md`

- Outcome: `fix spec`.
- Assessment: Confirmed (2 of 2 sub-items still hold on main 04a8d5a6; 0 fixed or covered). (1)
  CONTRACT/direct-agents.md:18-21 R-X7A0R summary says "an amber Experimental badge wherever the harness appears" with
  no pointer to detail, while lines 69-79 exempt post-selection labels (initial prompt placeholder/note, model field
  hint, More options, YOLO question, main action name) as carrying no badge and add accessible-name and
  non-focusable-note requirements, violating .agents/spec-compliance-review.md:226-228. (2)
  CONTRACT/direct-agents.md:72-74 explains omitting those post-selection badges "since the badge on the chip (or on the
  held agent) and the callout are on screen beside it", but
  crates/gui/farhelm-gui/src/launcher/view.rs:2093-2097,2121-2123,2947-2972,3200-3223, launcher/view/browse.rs:206-255,
  and components/dialog.rs:512-543 place the agent chips and callout in the scrolling body while pinning the footer
  (Launch button and notices) separately, so a tall form (such as an open folder listing of up to 200 entries) scrolls
  the chips and callout out of view while the footer stays visible. Spec wording issue only; no code defect claimed.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: A small, clear specification cleanup prevents future
  reviewers or agents from misapplying the summary line or relying on an untrue visibility assumption, with no code
  churn.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: Update R-X7A0R in CONTRACT/direct-agents.md so its summary scopes the amber Experimental badge to
  places where the user chooses the agent (and the held agent in Restart with), notes the accessible-name and
  warning-callout requirements, and points to the detail for exclusions and wording; revise the detail rationale on
  lines 72-74 so it no longer claims the chip badge and callout are always simultaneously on screen beside the pinned
  footer (refer instead to marking the choice in the same form). Run python3 -B scripts/spec-for check. Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 02: `trailing-experimental-selected-color.md`

- Outcome: `fix spec`.
- Assessment: Confirmed on main 04a8d5a6. crates/gui/farhelm-gui/src/components/warn_badge.rs:17-26 switches to
  (palette.on_fill, theme::SELECTED_TEMPLATE_TAG_BORDER, theme::SELECTED_TEMPLATE_TAG_GROUND) — white text with
  translucent white border and wash (theme.rs:64-66) — whenever on_fill is true, bypassing palette.warn and
  palette.warn_badge_bg. Callers pass selected/highlighted as on_fill in components/radio_group.rs:1098-1103 (agent
  chips), launcher/view/search.rs:1117-1128,1224-1241 (narrow search results), launcher/view/search/start.rs:719,780
  (wide search and start-column templates), and launcher/view/model_field.rs:423-428 (model dropdown rows). Meanwhile
  CONTRACT/launcher-composer.md R-QXVGM requires "experimental-agent badges and callouts use yellow warning colors" and
  CONTRACT/direct-agents.md R-X7A0R requires "an amber Experimental badge", neither stating an exception for selected
  surfaces. However, warn_badge.rs:14-16 documents this as an intentional contrast choice ("amber cannot be read" on the
  accent selection fill). Source-verified only; no visual rendering checked.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: The white-on-accent styling was chosen deliberately for
  readability on the selection fill, matches other selected tags in the launcher, and sits right above the amber warning
  callout once selected; recording the exception in the spec resolves the discrepancy cleanly without visual churn.) on
  the 2026-12-12 triage page (submission 1).
- Completion criteria: Either (if fix spec) add an explicit selected-surface contrast exception to R-X7A0R in
  CONTRACT/direct-agents.md and R-QXVGM in CONTRACT/launcher-composer.md stating that Experimental badges on
  accent-filled selected chips or highlighted rows use inverse contrast styling instead of amber, and run python3 -B
  scripts/spec-for check; or (if fix code) give warn_badge an opaque amber/warning fill with contrasting ink on selected
  surfaces in both light and dark themes and refresh affected GUI goldens. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 03: `trailing-experimental-results-clipped.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main 04a8d5a6; no runtime rendering observed. In narrow launcher search popovers
  (crates/gui/farhelm-gui/src/launcher/view/search.rs:1117-1128,1224-1241), badged() returns words directly when
  !experimental, but for experimental rows wraps them in div().min_w_0().truncate() beside a non-shrinking warn_badge.
  GPUI's .truncate() disables wrapping and ellipsizes the tail (vendor/gpui-pre/src/styled.rs:137-141), whereas wide
  typed search uses middle truncation (.text_ellipsis_middle(), launcher/view/search/start.rs:705) and non-experimental
  narrow rows do not apply .truncate(). Because Row::words (launcher/search.rs:349-362) places the full template name
  (up to 128 bytes) or model ID (up to 256 bytes) before the trailing agent suffix and Row::help
  (launcher/search.rs:450-459) uses identical fixed hover text for all experimental templates or models, two long
  experimental names or model IDs differing only at the end can render identically and show identical tooltips in a
  narrow window (minimum 720px), and a long model ID can clip its "(Antigravity (ACP), past launch)" suffix. Accessible
  names remain distinct, and picking a row only edits the draft without launching. No spec rule forbids truncation here
  (CONTRACT/desktop-chrome-and-ui.md R-SXMET applies only to quick-switcher result counts).
- Decision: Accepted Q3 per-item recommendation (`fix code`: The wide search pane already preserves endings with middle
  truncation and wraps the experimental badge; bringing narrow rows into line (and/or naming the item in hover help) is
  a small, low-risk usability improvement that closes an unintended regression from adding the badge.) on the 2026-12-12
  triage page (submission 1). The maintainer requires an actual-complexity gate.
- Completion criteria: Make long experimental template and model search results distinguishable in narrow launcher
  windows—for example by using middle truncation (matching wide typed search) or wrapping the experimental badge below
  the text, and/or including the full escaped template name or model ID in the row's hover help—and add a
  real-text-layout test (per R-VE9DD) at minimum window width covering two long shared-prefix experimental names. If
  execution reveals significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause
  and continue the drain. No line-count gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 04: `trailing-experimental-recents-direction.md`

- Outcome: `fix code`.
- Assessment: Confirmed (2 of 2 sub-items still hold on main 04a8d5a6; 0 fixed or covered).
  crates/gui/farhelm-gui/src/launcher/recents.rs:331-408 (summary_before_permissions, wrapper_summary,
  selection_summary, summary_without_wrapper) concatenates untrusted host/user values (model ID, custom agent name/ID,
  custom permission flags, wrapper prefix) with app words ("Model: ", " · Effort: ", " · Experimental", " · Permissions:
  ", "Wrapper: ") into a plain String. Callers then wrap that whole String as a single HostText part inside a
  HostSentence: (1) recent setup labels/tooltips in launcher/view/search/start.rs:300-308 and
  launcher/search.rs:376-385,472-482, plus narrow search row lines in launcher/view/search.rs:1361-1396; (2) the
  directly visible saved retired-agent (Cursor) summary in Clone/Replace with at launcher/view.rs:2101-2116.
  HostSentence (host_text.rs:634-658) places one LRI/PDI isolate per host part, so those embedded host values are not
  isolated from app labels. This directly contradicts crates/gui/farhelm-gui/src/components/CONTRACT.md:192-205: R-V21EK
  ("A host sentence (`HostSentence`) is one text element, so it wraps between words, with each host value inside a
  left-to-right isolate (U+2066 … U+2069)") and R-N9C6S ("Host text is never concatenated with the app's words in any
  other way than a host sentence"), neither carrying an open-question:. Hidden characters are still escaped and no
  spoofed consent or security bypass is established. Basis: All three clearly_settled conditions in
  review_feedback_queue/.agents/triage.md hold: (a) crates/gui/farhelm-gui/src/components/CONTRACT.md R-V21EK ("A host
  sentence (`HostSentence`) is one text element, so it wraps between words, with each host value inside a left-to-right
  isolate (U+2066 … U+2069)") and R-N9C6S ("Host text is never concatenated with the app's words in any other way than a
  host sentence") state the required behavior in so many words with no open-question:; (b) current code on main 04a8d5a6
  contradicts both in launcher/recents.rs:331-408 and its callers (start.rs:305, search.rs:382,478,
  view/search.rs:1363,1374,1393, view.rs:2104-2114); (c) building the summaries as structured HostSentence parts follows
  directly with no design choice, no spec change, and overturns no deliberate choice in code.
- Decision: Recorded without asking under the clearly settled rule (`review_feedback_queue/.agents/triage.md`,
  "Preparing each item"). The maintainer subsequently replaced the 100-line size gate with the actual-complexity gate.
- Completion criteria: Replace the plain-string concatenation in crates/gui/farhelm-gui/src/launcher/recents.rs
  (summary_without_wrapper, selection_summary, summary_before_permissions, wrapper_summary) with structured HostSentence
  builders that emit app labels via .text(...) and each host/user value (model ID, custom agent name/ID, custom flags,
  wrapper prefix) via .host(...) or .mono(...) so each host value gets its own LRI/PDI isolate per R-V21EK and R-N9C6S.
  Update all callers (launcher/view/search/start.rs, launcher/search.rs, launcher/view/search.rs, and launcher/view.rs
  for saved retired agents) and add tests verifying per-value direction isolation for both recent setups (with
  Experimental/model/wrapper) and saved Cursor summaries (with model/Custom flags). Size gate: if the implementation
  diff (code, tests, and docs, excluding TRIAGE_OUTCOMES.md, queue removal, and changelog fragment) exceeds about 100
  lines, block execution and return to the maintainer. If execution reveals significant complexity the plan didn’t
  anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count gate. Remove the
  feedback file and its index entry.
- Execution: pending.

#### PR 05: `trailing-experimental-show-all-index.md`

- Outcome: `fix code`.
- Assessment: Confirmed in source on main 04a8d5a6; no runtime check performed.
  crates/gui/farhelm-gui/src/launcher/view/model_field.rs stores the keyboard highlight as a raw numeric index in
  FieldList.highlighted (Option<usize>, field_list.rs:81), rather than a ModelOption identity. In New with an agent
  chosen while the async catalog read (launcher/view.rs:506-530) is still pending, model_rows(cx)
  (model_field.rs:89-100, model.rs:104-129) yields [HarnessDefault, ShowAll] (indices 0 and 1). Pressing Up sets
  highlighted = Some(1) (ShowAll). When read_catalog installs launcher.catalog = Some(catalog) (view.rs:511) and calls
  cx.notify() (whose comment on line 514 mistakenly assumes "Any explicit keyboard target still follows its row"),
  model_field.list.highlighted is never remapped. Now model_rows(cx) inserts catalog models before ShowAll, so index 1
  becomes the first catalog model. Both draw_model_rows (model_field.rs:357-360,384-386,417-427) and model_enter
  (model_field.rs:180-189, model.rs:181-187) resolve index 1 against the new list, painting the model as selected and
  applying it (closing the list, and potentially switching agents when show_all is already true) instead of toggling
  ShowAll. Not covered by R-WRWWN/R-5NHH8 (the shifted highlight persists after redraw) or FILTER.md (does not require a
  sub-second user race once shifted). Not clearly_settled because R-95K17 covers highlight-vs-typed precedence and
  R-DTNEW covers the command pane's setups/templates, not the model field specifically.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Tracking the highlighted option by identity is a small,
  self-contained fix in one file and matches both how the launcher's search pane already behaves and what the catalog
  loader's own comment assumed.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Track the Model field's explicit keyboard highlight by option identity (ModelOption) rather than
  a raw numeric index in crates/gui/farhelm-gui/src/launcher/view/model_field.rs so arriving catalog rows keep the
  highlight on ShowAll (or the chosen model) across updates and redraws; add a regression test covering Up onto ShowAll
  before the catalog reply arrives followed by catalog arrival and Enter. If execution reveals significant complexity
  the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the drain. No line-count
  gate. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 06: `trailing-experimental-model-accessibility.md`

- Outcome: `fix spec`.
- Assessment: Confirmed in source on main 04a8d5a6; no screen-reader runtime check performed.
  crates/gui/farhelm-gui/src/launcher/INTERNALS.md:89-90 R-JE7NV states "Model rows are not tab stops: Arrow and Enter
  reach them through the input's active descendant, and Tab leaves the field" (migrated from the legacy WebKit combobox,
  spec-lore/ledger/old-index.jsonl:1230). In current GPUI code, zero call sites in crates/gui/farhelm-gui/src/ call
  aria_active_descendant. OptionRow (components/option_row.rs:183-185) sets Role::ListBoxOption, aria_label (including "
  · Experimental"), and aria_selected(selected), inside a separate non-focusing floating popover
  (launcher/view/field_list.rs:128-149). Vendored GPUI's A11yNodeBuilder
  (vendor/gpui-pre/src/window/a11y.rs:381-385,564-576) only honors active_descendant when an ancestor of the node is
  focused, so adding the call inside the separate popover layer alone would not wire the relationship without patching
  vendored GPUI or changing how popover layers attach to the accessibility tree. Arrow/Enter navigation, Tab leaving the
  field, and each row's accessible name all work. Not clearly_settled because fixing it in code requires a non-trivial
  cross-layer GPUI/accessibility design (or vendored GPUI patch) affecting all OptionRow popovers, while R-JE7NV's
  active-descendant phrasing reflects legacy DOM mechanics.
- Decision: Accepted Q3 per-item recommendation (`fix spec`: Supporting active-descendant across a separate overlay
  layer requires patching the vendored UI toolkit and touches every floating dropdown in the app, whereas the rule's
  wording is a leftover from the old web-based launcher; documenting the limitation aligns the rule with reality without
  taking on a vendored toolkit patch right now.) on the 2026-12-12 triage page (submission 1).
- Completion criteria: If fix spec: revise R-JE7NV in crates/gui/farhelm-gui/src/launcher/INTERNALS.md to remove the
  legacy active-descendant claim and align with R-1A6DV / R-EC8PY (non-focusing floating OptionRow list exposing
  aria_selected and accessible names while focus stays in the input), explicitly documenting the GPUI cross-layer
  active-descendant limitation as an accepted gap (citing vendor/gpui-pre's focused-ancestor constraint), and run
  python3 -B scripts/spec-for check. If fix code: patch vendored GPUI (with its patch file per vendor/README.md) and the
  layer/OptionRow plumbing so a focused field can designate an active descendant in its floating popover, and verify the
  resulting accessibility tree on arrow navigation. Remove the feedback file and its index entry.
- Execution: pending.

#### PR 07: `trailing-experimental-slot-tooltip.md`

- Outcome: `fix code`.
- Assessment: Confirmed (2 of 2 sub-items still hold on main 04a8d5a6; 0 fixed or covered). In
  crates/gui/farhelm-gui/src/launcher/view/search.rs:1068-1144, each typed search result row is given a position-based
  ID format!("launcher-search-option-{index}"), contradicting crates/gui/farhelm-gui/INTERNALS.md:180-185 R-SAMRN
  ("Element ids are (component, domain id) pairs. Ids from indices go wrong: the same id with a different state type
  panics, and an index id follows the position, not the thing"). Two confirmed effects follow when a background
  catalog/template push removes the template at slot index and shifts another template into that slot while the pointer
  stays still: (1) badge22: OptionRow (components/option_row.rs:213, components/mod.rs:386-410) keys TooltipOwner by
  that slot ID, so GPUI keeps the same TooltipOwner entity and hover_listener_state
  (vendor/gpui-pre/src/elements/div.rs:3228-3258); layers::help_drawn (layers/tooltip.rs:568-600, implementing R-KYSGE)
  preserves a waiting or showing tooltip for the same owner, leaving the removed experimental template's tooltip over
  its ordinary replacement (or vice versa) until the pointer moves away. (2) badge23: GPUI stores pending_mouse_down
  under the element's global ID (vendor/gpui-pre/src/elements/div.rs:3178-3225); if a template is removed and the list
  redraws between mouse-down and mouse-up while the pointer stays in that slot, release fires the replacement row's
  on_click closure (capturing SearchChoice::new(replacement)), so take_drawn_search_row (view/search.rs:366-379) sees
  the replacement exists and applies it to the draft (clearing the query) instead of refusing the vanished choice per
  CONTRACT/launcher-composer.md R-WHFSN. Note: existing tests rely on launcher-search-option-{index} debug selectors
  (e.g., goldens/launcher.rs, view_tests.rs, environment_*_tests.rs), so test selectors must remain distinct or be
  updated, and fixing badge23 also requires deciding whether mid-click removal silently cancels the press (via
  choice-keyed ID alone) or preserves the pressed choice to show R-WHFSN's stale-choice banner. Source-verified only; no
  runtime observation.
- Decision: Accepted Q3 per-item recommendation (`fix code`: Keying search rows by choice identity fixes both the stale
  Experimental tooltip and the wrong-row click transfer in one clean change that aligns with the app's own rule against
  position-based element identifiers.) on the 2026-12-12 triage page (submission 1). The maintainer requires an
  actual-complexity gate.
- Completion criteria: Key launcher search OptionRow element and tooltip-owner identity by stable choice identity
  (rather than slot index) in crates/gui/farhelm-gui/src/launcher/view/search.rs per R-SAMRN, while preserving or
  cleanly updating test selector lookups (launcher-search-option-*) used by existing tests. Decide and test whether
  removing a row between mouse-down and mouse-up silently drops the press or reports R-WHFSN's stale-choice refusal, and
  add regression tests for both a template removal under a stationary pointer (clearing/updating the Experimental
  tooltip) and a template removal between press and release (never applying the replacement). If execution reveals
  significant complexity the plan didn’t anticipate, use `queue block` on that plan, explain the cause and continue the
  drain. No line-count gate. Remove the feedback file and its index entry.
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

The 7-PR stack structure and visible-control-actions dependency are justified, and none of the fixes requires a new
subsystem: every code fix can reuse existing farhelm-gui mechanisms (HostSentence, flex_wrap + warn_badge,
field_list::step, SearchChoice, OptionRow, with_real_text_system). Concrete findings avoid over-engineering (no generic
FieldList<T>, no new SummaryPart enum, no OptionRow debug_selector split), catch two codebase traps (middle truncation
alone fails for long model IDs due to the 33-char agent/past-launch suffix; recents.rs misses LaunchEffortValue::Custom
and start.rs:506-520), fix draft.md's spec-for routing list, and surface one genuine unresolved product fork from
outcomes.md (PR 07 mid-click removal across a redraw) plus one close reuse-vs-scope call (PR 04
explicit_before_permissions / session_list/summary.rs).

PR 01 (trailing-experimental-label-rule.md, fix spec): Edit R-X7A0R summary (CONTRACT/direct-agents.md:18-21) and detail
rationale (:69-79); run scripts/spec-for check. PR 02 (trailing-experimental-selected-color.md, fix spec): Add
selected-surface inverse-contrast exception to both summary and detail of R-X7A0R (CONTRACT/direct-agents.md) and
R-QXVGM (CONTRACT/launcher-composer.md:41-42,213-217); run scripts/spec-for check. PR 03
(trailing-experimental-results-clipped.md, fix code): Wrap narrow experimental search rows in
crates/gui/farhelm-gui/src/launcher/view/search.rs:1117-1128 using flex_wrap (reusing
launcher/view/search/start.rs:523-536,711-720; no flex_1 per R-44AXK) while keeping single-line badged() (:1224-1241,
optionally with .text_ellipsis_middle()) for start.rs:780 and model_field.rs:423; include escaped template name/model ID
in Row::help (crates/gui/farhelm-gui/src/launcher/search.rs:450-459, updating launcher/search_tests.rs:1428); add an
R-VE9DD test at bootstrap::MIN_WINDOW_SIZE in launcher/search_view_tests.rs reusing view_tests::with_real_text_system,
shows_badge, and paints_words_whole. PR 04 (trailing-experimental-recents-direction.md, fix code): Replace plain-string
builders in crates/gui/farhelm-gui/src/launcher/recents.rs:331-408 (plus LaunchEffortValue::Custom via .host(...), and
optionally explicit_before_permissions at :316-328) with HostSentence-appending builders directly (no new Part enum;
mirror view/search.rs:1245 recent_agent_words); update callers in launcher/search.rs:376-385,472-482,
launcher/view/search.rs:1361-1396, launcher/view/search/start.rs:300-308,506-520, launcher/view.rs:2101-2116 (and
session_list/summary.rs:278-280 if explicit_before_permissions is converted). PR 05
(trailing-experimental-show-all-index.md, fix code): Store highlighted: Option<ModelOption> on ModelField in
crates/gui/farhelm-gui/src/launcher/view/model_field.rs (leaving FieldList non-generic/untouched and reusing
field_list::step like SearchBox at view/search.rs:315), resolve by ModelOption equality in model_highlight/model_enter,
guard vanished explicit highlight in model_enter, clear on focus/type/ShowAll/close; add regression test in
launcher/view_tests.rs. PR 06 (trailing-experimental-model-accessibility.md, fix spec): Revise R-JE7NV in
crates/gui/farhelm-gui/src/launcher/INTERNALS.md:89-90,399-404 to align with R-1A6DV/R-EC8PY and note
vendor/gpui-pre/src/window/a11y.rs focused-ancestor gap; run scripts/spec-for check. PR 07
(trailing-experimental-slot-tooltip.md, fix code): Derive stable "launcher-search-option-<kind>-<key>" OptionRow IDs
from SearchChoice in crates/gui/farhelm-gui/src/launcher/view/search.rs:1068-1144 (matching same_search_choice at
:947-964, keeping OptionRow's id == debug_selector invariant), update positional "launcher-search-option-{index}"
lookups across the 10 test/golden files (keeping prefix lookups working and leaving start.rs:298 out of scope), and add
stationary-pointer tooltip and mid-click removal tests in launcher/search_view_tests.rs. Also fix draft.md's spec-for
path list (drop stray scripts/spec-for and unedited files, add launcher/search.rs and launcher/view/search/start.rs).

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
`cargo xtask records path plan/experimental-agent-labels` (`plans/.agents/outside-files.md`, "Files outside the
repository"). Its `log.md` is this plan's working log — never create a log file beside the checkout. Invoke the
`agent-resumeable` skill on that `log.md` path. If `log.md` already exists or open `plan/experimental-agent-labels/*`
PRs exist on GitHub, read the entire log, all open `plan/experimental-agent-labels/*` PRs, and any `## Decisions`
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
  on `main@origin` (or on this plan's own open `plan/experimental-agent-labels/*` PRs when resuming, after a careful
  rebase onto `main@origin` per `.agents/careful-rebase.md`); never base on another plan's PRs.
- Name bookmarks `plan/experimental-agent-labels/<nn>-<short-name>` (for example
  `plan/experimental-agent-labels/01-...`).
- Every PR stays a **draft**. Never mark a PR ready, enable auto-merge, or merge.
- Restructure an earlier PR in this plan's stack rather than stacking a correction commit on top (including open PRs
  created by an earlier run of this plan). Do not create cross-PR churn within the stack.
- Never edit anything under `plans/` in any code or bookkeeping PR of this stack.
- Before every push of a `plan/experimental-agent-labels/*` bookmark, run
  `scripts/plans-queue.py --repo scode/farhelm status` and confirm this plan's line still carries your claim ID, then
  push records (`cargo xtask records push plan/experimental-agent-labels executor -m 'push <bookmark>'`), then push the
  bookmark, and log the pushed commit ID in `plan/experimental-agent-labels`'s `log.md` (`plans/.agents/executing.md`,
  step 9).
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

- **Status file:** `farhelm-plan-experimental-agent-labels-watchdog.json` in the parent directory of the executing
  checkout (derived per `scode-build-goal`, "Placing the files"), never inside the `plan/experimental-agent-labels`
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

Log major design and implementation decisions in `plan/experimental-agent-labels`'s `log.md` as they happen with a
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

This goal is done when the linear stack of open draft `plan/experimental-agent-labels/*` PRs (open, not ready, not
merged) covers every outcome listed in `## The goal`, every PR has passed its Opus 5.5 high review gate and required
spec-compliance reviews, all `review_feedback_queue/` removals and `TRIAGE_OUTCOMES.md` -> `TRIAGE_OUTCOMES_ARCHIVE.md`
graduations are in place, and the latest `## Decisions` entry on `main@origin` (if any) is satisfied. Delivering the
closing report (`plans/.agents/executing.md`, step 11) is the executor's closing step after the goal is done.

## Spec compliance

### Planning routing commands

```bash
python3 -B scripts/spec-for CONTRACT/desktop-chrome-and-ui.md CONTRACT/direct-agents.md CONTRACT/launcher-composer.md crates/gui/farhelm-gui/INTERNALS.md crates/gui/farhelm-gui/src/components/CONTRACT.md crates/gui/farhelm-gui/src/components/warn_badge.rs crates/gui/farhelm-gui/src/launcher/INTERNALS.md crates/gui/farhelm-gui/src/launcher/recents.rs crates/gui/farhelm-gui/src/launcher/view.rs crates/gui/farhelm-gui/src/launcher/view/model_field.rs crates/gui/farhelm-gui/src/launcher/view/search.rs scripts/spec-for
python3 -B scripts/spec-for --part launcher-composer
python3 -B scripts/spec-for --part templates
python3 -B scripts/spec-for --part launch-agent-options
```

### Must honor

- R-48XTJ: Keep experimental detection on LaunchHarness::is_experimental with no per-harness branches in shared code.
- R-KJ5VF: Keep wide and narrow launcher search, recent setups, and template rows consistent in behavior.
- R-07RYQ: Escape all host/user text shown outside a terminal, including hover help and accessible names.
- R-A373P: Exercise narrow launcher truncation at the 720x560 minimum window size.
- R-4J7VJ: Keep meaningful hover help explaining the Experimental badge on every badged launcher control.
- R-7WYCK: Preserve hover delay and transition timing when keying search rows by choice identity.
- R-NPQ44: Keep launcher list hover help placed beside the list with notch and ring.
- R-R6TZG: Keep warning and experimental text exposed in accessible names on every badged row and chip.
- R-ZQ9X6: Make the model dropdown highlight and typed search row identity follow the choice, not slot position.
- R-RBT5F: Never disturb typed text, caret, or focus in the model field when catalog data arrives.
- R-2J825: Never activate a replacement search row when the pressed row disappears mid-click.
- R-G9KB0: Act only on the drawn target frame, ignoring a release whose pressed search row unmounted.
- R-W091R: Keep narrow launcher search results rendered below the command field while wide results occupy the side
  column.
- R-WHFSN: Preserve the fixed stale-choice refusal (keeping query and clearing highlight) for withdrawn rows clicked
  before redraw, and never apply a replacement row.
- R-E3V4R: Keep the experimental warning callout out of launcher Tab order.
- R-98DHP: Keep cross-agent model picking (Show all) switching harness as specified.
- R-PZTP9: Keep exact family-word highlighting working in the model field alongside identity-tracked explicit
  highlights.
- R-SBTHP: Keep current models listed before Older models in the model field and search.
- R-WQSFF: Keep saved retired Cursor launches readable in Clone and Replace with.
- R-RJFDG: Keep custom agent display name and fallback ID properly isolated in recent setups.
- R-1CA9Z: Route host text, badges, option rows, and tooltips through their single owning foundations (components,
  layers).
- R-T2TN6: Cover every code fix (PR 03, 04, 05, 07) with deterministic in-process GUI tests.
- R-G645K: Add no unwrap or expect in production GUI code.
- R-SAMRN: Give every typed search OptionRow a collision-free (component, domain id) element ID rather than a slot
  index.
- R-VZ0AB: Keep element and HostSentence IDs unique across all rendered search rows, including across Row variants.
- R-VE9DD: Use the real text system (HeadlessAppContext with real text system) for PR 03's narrow truncation test.
- R-A9CWW: Keep min_w_0 on shrinking text containers beside warn_badge so the badge never clips.
- R-44AXK: Avoid flex_1 on repeated text option rows in launcher search.
- R-7KPFS: Keep untrusted host/user strings wrapped as HostText without raw string interpolation.
- R-BHA03: Draw all host/user values through the single escaping element.
- R-3K9DF: Never write escaped display spellings back into saved values.
- R-V21EK: Isolate every host/user value in its own HostSentence LRI/PDI isolate, including explicit_before_permissions
  and start.rs launcher-recent-details.
- R-N9C6S: Never concatenate host/user text with app labels outside HostSentence (including recents.rs helpers and
  Row::help).
- R-95RYK: Build hover help naming any host/user value (template name, model ID, recent setup) through HostSentence.
- R-1A6DV: Keep OptionRow non-focusing in both model and search lists.
- R-EC8PY: Keep keyboard focus in the model input and search field as option selection moves.
- R-ZXHK1: Use only theme tokens in warn_badge and row styling.
- R-CE2QH: Keep model combobox filtering and foreign-harness suffixing intact.
- R-95K17: Keep Enter applying the arrow-highlighted model row over typed text.
- R-KT8B8: Keep Older models headings excluded from keyboard selection.
- R-KSDXN: Keep stale-choice refusals clearing highlight and closing results while preserving the query.
- R-KYSGE: Use distinct choice-keyed IDs so a shifted replacement row gets a fresh TooltipOwner rather than inheriting a
  removed row's tooltip.
- R-STXSN (INTERNALS.md): Product parts govern observable behavior; surface code/spec conflicts rather than silently
  resolving them.
- R-F64VS (INTERNALS.md): Obtain explicit maintainer approval of verbatim wording before modifying maintainer-confirmed
  decisions R-X7A0R and R-QXVGM.
- R-4DGJ9 (INTERNALS.md): Reconcile detailed contracts and citations referencing R-X7A0R or R-QXVGM when those rules
  change.
- R-48XTJ (INTERNALS.md): Keep experimental and retired harness checks exhaustive through LaunchHarness methods with no
  per-harness branches in shared code.
- R-KJ5VF (CONTRACT/global.md): Keep equivalent launcher controls consistent across wide/narrow layouts and
  keyboard/pointer selection.
- R-BN9KY (CONTRACT/global.md): Treat host- and user-supplied launch values as untrusted in every rendered summary and
  tooltip.
- R-WKWRY (crates/INTERNALS.md): Keep cargo clippy --all-targets -- -D warnings green across every PR.
- R-N5DRS (crates/INTERNALS.md): Keep GPUI (0.3.12) and GPUI Kit (0.9.1) pinned unchanged (PR 06 aligns R-JE7NV rather
  than patching vendored GPUI).
- R-5D77E (CONTRACT/templates.md): Keep tl:name launcher search offering templates by name and applying only the chosen
  template.
- R-SN1KA (CONTRACT/harness-grok.md): Keep saved old Grok choices readable without conversion in Clone and Replace with,
  and old Grok recent setups hidden.
- R-FYFY9 (CONTRACT/harness-grok.md): Keep Clone and Replace with displaying saved old Grok choices and requiring an
  explicit change or removal.
- R-GV6GH (CONTRACT/session-creation.md): Keep Command-tab search offering agents, models, and recent setups and
  switching to Agent when accepted.
- R-5HJ9N (CONTRACT/checkouts.md): Keep saved managed-checkout recent setups displaying repository intent and agent
  choices.
- R-SM6K2 (CONTRACT/environments-sandbox-sessions.md): Keep sandbox recent setups preserving recipe/place display and
  fresh-sandbox launch intent.
- R-9E7MH (CONTRACT/environments-containers.md): Keep container recent setups preserving recipe/container-host display
  and fresh-container launch intent.
- R-WHFSN (CONTRACT/launcher-composer.md): Show the fixed stale-choice refusal and keep the query when a highlighted or
  pre-redraw clicked choice disappears; never apply a replacement row on mid-press removal.
- R-W091R (CONTRACT/launcher-composer.md): Keep wide and narrow launcher search layouts consistent without clipping long
  experimental names identically.
- R-7Y3X4 (CONTRACT/launcher-composer.md): Keep the side column's recent setups and templates intact and marked across
  hand edits.
- R-BW6CV (CONTRACT/launcher-composer.md): Keep highlighted recent setups' Custom approval flags wrapping and paging
  below results.
- R-98DHP (CONTRACT/launch-agent-options.md): Keep picking another harness's model from the full model list switching
  harness without async catalog arrival shifting a Show all highlight onto a model.
- R-SBTHP (CONTRACT/launch-agent-options.md): Keep current models first, earlier versions under Older models, and
  past-launch matches in launcher search.

### Must change

Every spec edit below is an explicit step in this plan and MUST land in the PR whose code changes that behavior (never
deferred to a separate PR). Every product-rule (`CONTRACT/<part>.md`) and approval-gated rule (`R-7NVTN`) edit marked as
maintainer-approved below was approved verbatim by the maintainer on 2026-12-13.

#### 1. `R-X7A0R` in `CONTRACT/direct-agents.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary (CONTRACT/direct-agents.md:18-21):
  >
  > - R-X7A0R: Directly integrated agents are experimental and marked so: prominently in the launcher (an amber
  >   Experimental badge wherever the harness appears and an amber warning callout below the agent chips when selected),
  >   quietly in open sessions (the Agent tab's exp chip, a dim first-line notice, and · exp on the status line), and on
  >   their own Settings → Agents page; the agent CLI listing gains no field (R-WF3TF).
  >
  > Detail (CONTRACT/direct-agents.md:67-84):
  >
  > ### R-X7A0R: Experimental marking
  >
  > The launcher is where a user chooses the agent, so its marking is prominent. "Wherever the harness appears" covers
  > the agent's chip, its search results in the wide and narrow layouts (the agent type, its catalog and past-launch
  > models, and templates that choose it), the model list's rows that name it, recent setups that ran it, and the held
  > agent of Restart with: the places where the user chooses it. Text that names the agent once it is chosen (the
  > initial prompt's placeholder and note, the model field's hint, More options, the YOLO question, the main action's
  > name) carries no badge, since the badge on the chip (or on the held agent) and the callout are on screen beside it.
  > Since the badge is a warning, each badged place also says "Experimental" in its accessible name (R-R6TZG). In
  > Restart with the held agent stands where the agent chips stand, so the callout sits below it. The callout says the
  > integration is early, not yet expected to give a good experience and may change or break between releases, and
  > points to an agent in terminal mode for everyday work; it is a note rather than an alert, since it says nothing new
  > after it appears, and takes no Tab stop (R-E3V4R). Its words name no agent, since what is experimental comes from
  > the agent type alone (R-48XTJ).
  >
  > In an open session the marking stays quiet: it costs no steady-state height in the session view (R-HD5JQ) and keeps
  > its top row's fit (R-57121). The empty-fleet Welcome pane leaves experimental agents out (R-TSY1J). The agent CLI
  > says so only through the agent's display name (`Antigravity (ACP)`); its listing gains no field (R-WF3TF).

- **Approved / planned new text:**

  > Summary:
  >
  > - R-X7A0R: Directly integrated agents are experimental and marked so: prominently in the launcher (an Experimental
  >   badge — amber at rest, inverse contrast on accent-filled selected chips or highlighted rows — wherever the user
  >   chooses the agent and on Restart with's held agent, with "Experimental" in each badged place's accessible name,
  >   plus a non-focusable amber warning callout note below the agent chips or held agent when selected; exclusions and
  >   wording in detail), quietly in open sessions (the Agent tab's exp chip, a dim first-line notice, and · exp on the
  >   status line), and on their own Settings → Agents page; the agent CLI listing gains no field (R-WF3TF).
  >
  > Detail:
  >
  > ### R-X7A0R: Experimental marking
  >
  > The launcher is where a user chooses the agent, so its marking is prominent. The places where the user chooses the
  > agent are the agent's chip, its search results in the wide and narrow layouts (the agent type, its catalog and
  > past-launch models, and templates that choose it), the model list's rows that name it, and recent setups that ran
  > it; Restart with also badges its held agent. On an accent-filled selected chip or highlighted row, the Experimental
  > badge uses inverse contrast styling instead of amber so it stays readable against the selection fill (R-QXVGM).
  > Post-selection text that names the agent (the initial prompt's placeholder and note, the model field's hint, More
  > options, the YOLO question, the main action's name) carries no badge, since the form already marks the choice on the
  > chip (or held agent) and in the callout below it (even when a tall scrolling body scrolls them above the pinned
  > footer). Because the badge is a warning, each badged place also says "Experimental" in its accessible name
  > (R-R6TZG). In Restart with the held agent stands where the agent chips stand, so the callout sits below it. The
  > callout says the integration is early, not yet expected to give a good experience and may change or break between
  > releases, and points to an agent in terminal mode for everyday work; it is a note rather than an alert, since it
  > says nothing new after it appears, and takes no Tab stop (R-E3V4R). Its words name no agent, since what is
  > experimental comes from the agent type alone (R-48XTJ).
  >
  > In an open session the marking stays quiet: it costs no steady-state height in the session view (R-HD5JQ) and keeps
  > its top row's fit (R-57121). The empty-fleet Welcome pane leaves experimental agents out (R-TSY1J). The agent CLI
  > says so only through the agent's display name (`Antigravity (ACP)`); its listing gains no field (R-WF3TF).

#### 2. `R-QXVGM` in `CONTRACT/launcher-composer.md`

- **Approval status:** Maintainer-approved verbatim on 2026-12-13 (planning submission).
- **Current text:**

  > Summary (CONTRACT/launcher-composer.md:41-42):
  >
  > - R-QXVGM: In the launcher, input refusals, request errors, and experimental-agent badges and callouts use yellow
  >   warning colors; loading messages and typing hints use ordinary text; permission danger stays red.
  >
  > Detail (CONTRACT/launcher-composer.md:213-217):
  >
  > ### R-QXVGM: Message colors
  >
  > enforced_by:
  > test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::empty_results_say_why_and_warn_only_on_a_miss,
  > test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::an_experimental_agent_is_badged_and_warned_right_under_the_agent_choices,
  > review

- **Approved / planned new text:**

  > Summary:
  >
  > - R-QXVGM: In the launcher, input refusals, request errors, and experimental-agent badges and callouts use yellow
  >   warning colors (except Experimental badges on accent-filled selected chips or highlighted rows, which use inverse
  >   contrast styling); loading messages and typing hints use ordinary text; permission danger stays red.
  >
  > Detail:
  >
  > ### R-QXVGM: Message colors
  >
  > An Experimental badge drawn on an accent-filled selected chip or highlighted row switches from amber to inverse
  > contrast styling so the label stays readable over the selection fill (R-X7A0R).
  >
  > enforced_by:
  > test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::empty_results_say_why_and_warn_only_on_a_miss,
  > test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::an_experimental_agent_is_badged_and_warned_right_under_the_agent_choices,
  > review

#### 3. `R-JE7NV` in `crates/gui/farhelm-gui/src/launcher/INTERNALS.md`

- **Approval status:** Covered by settled triage decision (module/internal spec).
- **Current text:**

  > Summary (crates/gui/farhelm-gui/src/launcher/INTERNALS.md:89-90):
  >
  > - R-JE7NV: Model rows are not tab stops: Arrow and Enter reach them through the input's active descendant, and Tab
  >   leaves the field.
  >
  > Detail (crates/gui/farhelm-gui/src/launcher/INTERNALS.md:399-404):
  >
  > ### R-JE7NV: Model rows are not tab stops
  >
  > Why: blur closes the list, so a tabbable row would unmount under the keyboard and drop focus out of the surrounding
  > dialog.
  >
  > enforced_by: test:view_tests.rs::leaving_the_model_field_closes_its_list, review

- **Approved / planned new text:**

  > Summary:
  >
  > - R-JE7NV: Model rows are not tab stops: they render as non-focusing `OptionRow`s in a floating popover (R-1A6DV,
  >   R-EC8PY) exposing accessible names and selected state while focus stays in the input, Arrow and Enter act on them,
  >   and Tab leaves the field (cross-layer active-descendant accepted gap in detail).
  >
  > Detail:
  >
  > ### R-JE7NV: Model rows are not tab stops
  >
  > Model rows are drawn as non-focusing `OptionRow` elements inside a separate floating popover (R-1A6DV, R-EC8PY).
  > Each row exposes `Role::ListBoxOption`, its accessible name (including `" · Experimental"` when badged), and
  > `aria_selected`, while keyboard focus stays on the model input so Arrow and Enter act on the highlighted row and Tab
  > leaves the field.
  >
  > Why: blur closes the list, so a tabbable row would unmount under the keyboard and drop focus out of the surrounding
  > dialog.
  >
  > Accepted gap: the model input does not wire an `active_descendant` accessibility relationship to the highlighted
  > row. Vendored GPUI's `A11yNodeBuilder` (`vendor/gpui-pre/src/window/a11y.rs`) honors `active_descendant` only when
  > an ancestor of the target node is focused, so a focused input cannot designate an active descendant inside a
  > separate floating popover layer without patching vendored GPUI or changing how popover layers attach to the
  > accessibility tree.
  >
  > enforced_by: test:view_tests.rs::leaving_the_model_field_closes_its_list, review

### Planning spec-compliance findings carried into execution

- PR 04 (R-V21EK, R-N9C6S): expand the plan for crates/gui/farhelm-gui/src/launcher/recents.rs to also convert
  explicit_before_permissions (lines 316-328) and update recent_choice in
  crates/gui/farhelm-gui/src/launcher/view/search/start.rs (lines 506-520) — and align sibling caller
  crates/gui/farhelm-gui/src/session_list/summary.rs (lines 278-280) — so recent-setup detail lines isolate each
  host/user value rather than concatenating app labels and host text into one HostText.
- PR 06 (R-JE7NV): carry the explicit edit to R-JE7NV in crates/gui/farhelm-gui/src/launcher/INTERNALS.md (summary and
  detail) removing the legacy active-descendant claim and documenting GPUI's cross-layer active-descendant limitation as
  an accepted gap, add a dated history entry in spec-lore/crates/gui/farhelm-gui/src/launcher/HISTORY.md, and run
  python3 -B scripts/spec-for check.
- PR 01/02 (spec-lore & check): once the maintainer approves the exact wording for R-X7A0R and R-QXVGM, add a dated
  decision entry in spec-lore/HISTORY.md citing both IDs (per R-SMCM7/R-4DGJ9) and run python3 -B scripts/spec-for
  check.
- PR 04 (trailing-experimental-recents-direction.md): also convert explicit_before_permissions and recent_choice's
  launcher-recent-details in crates/gui/farhelm-gui/src/launcher/view/search/start.rs:506-520 (a direct caller of
  wrapper_summary) to structured HostSentence parts so it does not leave a live R-V21EK/R-N9C6S violation beside its own
  edit, and keep retired old Grok summaries (R-SN1KA, R-FYFY9) readable alongside Cursor in launcher/view.rs:2101-2118.
- PR 03 (trailing-experimental-results-clipped.md): account for all three callers of super::search::badged(...) — narrow
  search rows (search.rs:1117,1123), Model dropdown rows (model_field.rs:423), and wide start-column experimental
  template rows (start.rs:780) — verifying layout and goldens across all three surfaces (or scoping the narrow-row
  layout change cleanly).
- PR 07 (trailing-experimental-slot-tooltip.md): explicitly record in the plan that keying search rows by choice
  identity silently drops a press when a row unmounts and redraws between mouse-down and mouse-up (never applying the
  replacement), while pre-redraw clicks on a disappeared choice keep reporting R-WHFSN's fixed stale-choice refusal.

### Concern checklist answers

- **R-3BX7G: supervisor wire (messages, framing, hello, grid/direct-agent streams, stored launches):** no — GUI-only and
  spec-only changes; no helm–supervisor wire messages, framing, hello, grid/direct-agent streams, or stored launch
  formats change.
- **R-6D400: terminal and agent host wire (client tag, hello, adoption/replay, snapshots/checkpoints):** no —
  crates/terminal-host, crates/agent-host, client tags, hello negotiation, adoption/replay, and terminal snapshots/agent
  checkpoints are untouched.
- **R-RDJKN: release site and web (get.farhelm.io, farhelm.io, feedback endpoint):** no — no changes to what the app or
  helm fetches from get.farhelm.io or farhelm.io, or what the feedback endpoint accepts.
- **R-ZM4W8: persisted state (schema, file format, state-directory layout, stored data meaning or defaults):** no — no
  SQLite schema, file format, state-directory layout, stored data meaning, or persisted default changes.
- **R-QMPWJ: running sessions (older session or resumed conversation inputs/paths):** no — no changes to what a running
  session or resumed conversation hands Farhelm, or to any path running sessions reach.
- **R-C5698: installer and updater layout (installer writes, updater/uninstall reads, releases):** no — no changes to
  installer output, updater/uninstall reads, release artifacts, or Mac bundle layout.
- **Does it change what an older or newer component sees (wire message, protocol version, persisted row/file format,
  field meaning/default, or snapshot fixture)?:** no — no wire message, protocol version, persisted row/file format,
  field meaning/default, or snapshot fixture format changes.
- **Does it change what survives a restart of the helm, supervisor, or desktop app, or what a running session needs
  after an update?:** no — all seven PRs change only ephemeral launcher UI rendering/interaction state or spec wording.
- **Does it change the installer's or updater's layout, the Mac bundle, or what the release site serves?:** no —
  installer, updater, Mac bundle, and release site are untouched.
- **Does it change the CLI surface agents are taught, or what an agent sees in its terminal?:** no — CLI
  commands/flags/output and terminal contents/hooks are untouched.
- **Does it add an outbound connection, a credential flow, a trust decision, or a destructive action?:** no — no
  outbound connections, credential flows, trust decisions, or destructive actions are added or altered (PR 04 hardens UI
  direction isolation and PR 07 prevents unintended template selection on mid-click removal).
- **Does it add a per-harness or per-provider branch outside the places AGENTS.md, Code rules, names?:** no —
  experimental and retired agent checks continue to dispatch exhaustively through LaunchHarness::is_experimental,
  LaunchHarness::is_retired, and LaunchHarness::is_shell (must honor R-48XTJ).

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
