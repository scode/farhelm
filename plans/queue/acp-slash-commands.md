# Goal: Add initial slash commands and a slash-command menu to experimental ACP sessions

## The goal

Add a keyboard- and mouse-navigable slash-command menu triggered by typing `/` at the start of a single-line prompt in
directly integrated agent (ACP) sessions, wired to initial built-in commands (`/clear`, `/model`, `/effort`) plus any
commands the running agent advertises, and display the active model and effort alongside the mode in the session status
footer.

### Acceptance criteria

1. **Slash-command menu (`DirectAgentView`):**
   - Typing `/` at the start of a single-line prompt opens a non-focusing floating popover (`layers::Popover::floating`
     - `layers::surface(cx)` + `components::OptionRow::in_popover().compact()`) anchored above the prompt editor — and
       above any pending Ask Bar (`R-N40W8`, `R-G9KB0`) so permission details and buttons are never covered.
   - Opens only on a user edit that produces a single-line `/` draft (carrying the edit's `focus::Mark` per `R-35JH4`),
     never on remount from a restored draft (`R-F8PMQ`) or on a prompt-history walk.
   - Menu contents derive purely from the single-line draft text (no separate hidden stage state machine):
     - No whitespace (`/` or `/mo` or `/model`): lists built-in commands first (`/clear`, `/model`, `/effort`), followed
       by any agent-advertised commands from `SessionMeta.commands`, filtered live.
     - Space after a value command (`/model ` or `/effort `, optionally followed by filter text): drills down **in
       place** inside the same floating popover (never opening a nested popover per `R-9B0KF`) to show that category's
       advertised `ConfigChoice` items with the active value marked.
   - Keyboard and pointer interaction:
     - `Up` / `Down`: move highlight in the open menu (intercepted before prompt history in `on_vertical_if`).
     - `Tab` (plain `Tab` only, via `capture_action::<actions::FocusNext>` while open): completes the highlighted
       command (e.g., `/model `, `/effort `, `/clear`, or `/<agent-cmd> `). `Shift+Tab` stays unintercepted (`R-7Q1B1`),
       and closed-menu `Tab` stays unchanged.
     - `Enter` / mouse click on an `OptionRow` (focus stays in editor per `R-1A6DV`): runs the highlighted command,
       fills `/model ` or `/effort ` when choosing a value command without an argument, or applies the highlighted
       `ConfigChoice` and clears the draft (`keep_draft`).
     - `Escape`: closes the menu via `layers` (`R-REG31`) and sets a `dismissed` flag (cleared on next edit) without
       clearing the typed draft, dropping a queued prompt, or cancelling a running turn (`R-ATSYP`, `R-DBDAA`).
2. **Initial commands and unrecognized `/command` handling:**
   - **`/model [choice]` and `/effort [choice]`:** Read `ConfigCategory::Model` / `ConfigCategory::Effort` from
     `SessionMeta.config_options` and send existing `DirectAgentInput::SetConfigOption { option_id, value }`. If the
     agent advertises no option for that category (or a typed argument matches no choice), show a warning via existing
     `DirectAgentView::refusal`.
   - **`/clear`:** Sends a new protocol-neutral `DirectAgentInput::NewConversation` over the UI ↔ helm ↔ supervisor
     direct-agent stream (`PROTOCOL_VERSION` bump; **zero changes to `crates/agent-host` or the agent-host protocol**).
     On the supervisor:
     - Refused with a viewer warning (`R-HCKBW`) while a turn is running, a permission request is pending, prompts are
       queued, or the driver is not `Phase::Ready`.
     - Runs on its own mid-session reset path — **never** naively reusing initial startup's
       `open_with(Call::NewSession)` / `opened()` / `Phase::Opening`:
       - Never re-sends `plan.initial_prompt` (`R-W7G0Z`, `R-P62NG`, `R-JE2Q9`, `R-EY9J7`).
       - Keeps session status `Idle` while clearing (no `Idle → Running → Idle` work-burst/sound flicker per `R-8TS0Q` /
         `R-5SAXR`, no `CheckoutPrep` stderr per `R-8SQ2T`, and never sets `ended_before_opening` per `R-BDDCN`).
       - Re-sends launch instructions via `adapter.session_meta(plan)` (`R-C30Z4`, `R-ANJE2`), re-applies Guarded mode
         if launched Guarded (failing the run per `R-3CZP5` if Guarded cannot be applied to the new conversation),
         re-applies the pre-clear active model and effort from `state.meta.config_options`, and preserves any existing
         YOLO latch for the run (`R-P951M`, `R-30RW7`).
       - If `session/new` returns an RPC error or omits a non-empty `sessionId`, warns via `NoticeKind::Warning` and
         keeps the prior conversation and transcript intact (never moving the run to `Phase::Failed`).
       - Only once a new non-empty `sessionId` succeeds does it reset transcript, `earlier_omitted`, `plan`,
         `open_tools`, and `meta.commands`, swap the viewer broadcast channel (`R-ZE9PQ`, `R-05KGH`) in one step so
         viewers rebuild from a fresh snapshot (setting `self.jump = true` on the submitting viewer and letting
         `R-Q76YA`'s clamp-to-bottom naturally re-enable `following` on the empty cleared snapshot without breaking
         scrolled-up reattach snapshots), and update `state.session_id` so conversation capture updates for Restart when
         `can_continue()` is true (`R-K32D7`, `R-A6JEC`, leaving `continues_none` intact).
     - Counts as user attention in `crates/farhelm-helm/src/attention.rs` (`DirectInputTag::NewConversation`), clearing
       the session's blocked mark (`R-KAMR0`, `R-X79PX`, `R-QFDQ8`) and withdrawing held ntfy alerts (`R-8XZ82`).
     - Preserves Checkpoint Format 1 compatibility forever (`R-AE47K`, `R-HADPJ`, `R-FTVTY`): because Format 1 shipped
       with `#[serde(deny_unknown_fields)]`, any new checkpointed state/variant for mid-run `/clear` bumps the
       supervisor's opaque checkpoint blob to Format 2 (`FORMAT_V2 = 2`) with Format-2 golden blobs added beside
       untouched `v1/` goldens, while Format 1 remains decoded and adopted under test forever.
   - **Agent-advertised commands (`SessionMeta.commands`):** Selecting one sends `/<name>` (or whatever `/<name> ...` is
     in the editor) as a normal `SendPrompt` (no wire change to `CommandInfo`).
   - **Unrecognized `/something` on Enter:** Forwarded as a normal `SendPrompt` so pasted file paths (e.g. `/etc/hosts`)
     and trimmed/unadvertised commands keep working.
   - **`/mode` is explicitly out of scope** for this initial slice.
3. **Status footer readout & untrusted-text escaping:**
   - `DirectAgentView::status_line_element()` shows active model and effort alongside `mode <name>` when advertised,
     staying single-line with `· exp` at the right (`R-HD5JQ`, `R-X7A0R`).
   - Every host/agent-supplied string rendered in the slash menu, choice list, status footer, local warnings, tooltips,
     and accessible names (`CommandInfo` names/descriptions, `ConfigChoice` IDs/names/descriptions, `ModeInfo` names)
     goes through `HostText`/`HostSentence` (`R-TVR0D`, `R-67S0N`, `R-07RYQ`). Raw IDs stay on the wire only.
4. **Specs, manifests, docs, tests, and TODO:** Apply every spec edit and manifest fix in `## Spec compliance`, update
   `spec-lore/HISTORY.md` and `spec-lore/crates/farhelm-helm/src/session_list/HISTORY.md` (`R-4DGJ9`), update
   `website/src/content/docs/docs/using/work-in-a-session.mdx`,
   `website/src/content/docs/docs/using/keyboard-shortcuts.mdx`, and
   `website/src/content/docs/docs/using/session-list.mdx`, add thorough proto/helm/supervisor/GUI/e2e tests, and remove
   the covered `TODO.md` entry in the last code PR.

## Decisions already made

The maintainer settled these decisions during planning. Do not silently reverse them:

- **`/clear` starts a fresh conversation via ACP `session/new` (`DirectAgentInput::NewConversation`)** and clears the
  transcript, with **zero changes to `crates/agent-host` or the agent-host protocol** (confirmed explicitly with the
  maintainer: the wire change is strictly UI ↔ helm ↔ supervisor, and supervisor checkpoint Format 2 lives inside the
  opaque blob stored in agent-host's existing 16 MiB checkpoint slot).
- **Initial built-in commands are `/clear`, `/model`, `/effort`** plus agent-advertised commands (`/mode` is excluded).
- **Popover visual style is Style A:** Standard Farhelm floating popover (`layers::Popover::floating` +
  `layers::surface(cx)` + `components::OptionRow::in_popover().compact()`).
- **Unrecognized `/command` on Enter forwards as a normal prompt** (never refused locally).
- **Product rules approved:** The maintainer approved the new slash-command product rule in `CONTRACT/direct-agents.md`,
  the updates to `R-KAMR0` (`CONTRACT/session-status-row.md`) and `R-8XZ82` (`CONTRACT/notifications-alerts.md`) so
  `/clear` counts as user attention while `/model` and `/effort` stay non-attention, and the update to `R-Y35VV`
  (`CONTRACT/keyboard-focus.md`) so plain `Tab` completes the highlighted choice while the slash-command menu is open,
  all recorded verbatim in `## Spec compliance`.
- **PR review gate:** Single fresh-context `gpt-6.2-sol` agent at `high` reasoning effort with the general review
  charter below.
- **Release note:** `No release note needed.` (recorded in `## Release note`; PRs still carry changelog fragments per
  `AGENTS.md`, "Changelog fragments").

## Implementation outline and requirement sources

### Requirement sources

1. **User request and later decisions (verbatim TODO + planning answers):**
   - TODO entry: _"Add initial slash commands and a slash-command menu to experimental ACP sessions. With the new
     experimental ACP support, there do not seem to be any slash commands at all, or nothing intercepts `/` to show a
     menu of commands, so the interface feels dead. Add the first few slash commands to begin with, such as clearing,
     setting effort, and choosing a model."_
   - Maintainer constraint on `/clear`: _"Just want to make sure that you're just talking about the protocol between the
     UI, the Helm, and the supervisor, and that this is not going to change the agent host protocol."_ — Zero changes to
     `crates/agent-host` or its protocol.
   - Settled choices: full `/clear` (`NewConversation`), Style A (`OptionRow` standard popover), forward unknown
     `/command`, no `/mode`, approved product rules in `## Spec compliance`.
2. **Binding repository constraints:**
   - `CONTRACT/direct-agents.md` (new slash-command rule, `R-N40W8`, `R-ATSYP`, `R-TVR0D`, `R-X7A0R`, `R-P2FZ3`,
     `R-Q52B9`), `CONTRACT/session-status-row.md` (`R-KAMR0`, `R-P951M`, `R-X3YRS`, `R-SEM24`, `R-X68AF`, `R-4WQD3`,
     `R-NDD3T`), `CONTRACT/notifications-alerts.md` (`R-8XZ82`, `R-5SAXR`, `R-JGNN8`), `CONTRACT/session-list.md`
     (`R-8TS0Q`), `CONTRACT/session-creation.md` (`R-W7G0Z`, `R-P62NG`, `R-158VX`), `CONTRACT/harness-antigravity.md`
     (`R-JE2Q9`, `R-C30Z4`, `R-X38P6`, `R-CGZ9J`), `CONTRACT/agent-integration.md` (`R-ANJE2`, `R-035YF`, `R-WZ1M0`,
     `R-2353K`, `R-ZWYMS`), `CONTRACT/sessions-restart.md` (`R-75ND8`, `R-3VMY2`, `R-4JAN2`, `R-H4XZZ`, `R-BPTZ2`,
     `R-Q6EV7`, `R-S249S`), `CONTRACT/durability-and-upgrades.md` (`R-HECB1`, `R-JS9B1`, `R-5V0X2`, `R-5519D`),
     `CONTRACT/security.md` (`R-07RYQ`), `CONTRACT/helm-connection.md` (`R-G9KB0`), `CONTRACT/keyboard-focus.md`
     (`R-REG31`, `R-Y35VV`, `R-RBT5F`, `R-2805S`, `R-R6TZG`, `R-W4PPP`), `CONTRACT/desktop-chrome-and-ui.md` (`R-4J7VJ`,
     `R-04M12`), `CONTRACT/session-view.md` (`R-HD5JQ`), `CONTRACT/terminal-core.md` (`R-G77EW`, `R-E29QB`, `R-869QJ`,
     `R-WQ1JJ`, `R-7V91N`), `CONTRACT/global.md` (`R-0GZCQ`, `R-BN9KY`, `R-B9WN9`), `INTERNALS.md` (`R-48XTJ`,
     `R-4DGJ9`, `R-QDBET`, `R-5HAG9`).
   - Module contracts: `crates/farhelm-proto/CONTRACT.md` & `src/direct_agent/CONTRACT.md` & `INTERNALS.md`,
     `crates/farhelm-helm/src/session_list/CONTRACT.md` & `INTERNALS.md`,
     `crates/farhelm-helm/src/sessions/CONTRACT.md`, `crates/farhelm-helm-client/CONTRACT.md` (`R-NVPBC`, `R-FCWQN`),
     `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` & `INTERNALS.md`,
     `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (`R-BDDCN`, `R-FFRWB`, `R-30RW7`),
     `crates/farhelm-supervisor/src/service/core/CONTRACT.md` (`R-F9K19`),
     `crates/gui/farhelm-gui/src/components/CONTRACT.md` (`R-1A6DV`, `R-ZXHK1`, `R-7KPFS`, `R-BHA03`, `R-N9C6S`,
     `R-95RYK`, `R-NJES0`, `R-XWXS5`, `R-CEG08`), `crates/gui/farhelm-gui/src/layers/CONTRACT.md` (`R-3G09N`, `R-BB5SS`,
     `R-MRDFC`, `R-RWZ0K`, `R-X9JFN`, `R-SH3DN`, `R-Z0P6X`, `R-X7RG1`, `R-35JH4`, `R-9B0KF`),
     `crates/gui/farhelm-gui/src/focus/CONTRACT.md`, `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` &
     `INTERNALS.md`, `crates/gui/farhelm-gui/src/launcher/CONTRACT.md` (`R-EY9J7`),
     `crates/gui/farhelm-gui/INTERNALS.md` (`R-SAMRN`, `R-VZ0AB`), `crates/gui/INTERNALS.md` (`R-4K6V3`, `R-8MRC4`,
     `R-G645K`).
3. **Planner-proposed implementation choices (with reasons):**
   - **Reuse existing `SetConfigOption` and `SessionMeta`:** `DirectAgentInput::SetConfigOption`,
     `SessionMeta.commands`, and `SessionMeta.config_options` already work end-to-end across proto, helm, supervisor,
     and GUI `Transcript::meta()`.
   - **Text-derived menu model:** Derive the menu's command list vs. `/model ` / `/effort ` choice list from the
     editor's single-line string rather than maintaining a separate two-stage state machine, so Backspace, undo, paste,
     and restored drafts (`R-F8PMQ`) never desync.
   - **Reuse `OptionRow`, `layers::Popover::floating`, `DirectAgentView::refusal`, and `status_line_element()`:** Avoids
     bespoke row components (`R-1A6DV`) and avoids a second local-notice slot (note: `DirectAgentView::refusal`
     currently renders plain `SharedString`, so any local warning quoting user- or agent-supplied text must use
     `HostText`/`HostSentence` per `R-67S0N`/`R-07RYQ`; repeated text rows in the popover must use a computed width
     rather than `flex_1` per `R-MH2DV`/`R-44AXK` because command/choice lists can hold up to 512 entries). Add a named
     `Placement::Above` / `Anchor::above()` in `crates/gui/farhelm-gui/src/layers.rs` (preferring
     `anchor.top() - POPOVER_GAP - size.height` when it fits above, falling back below only if it does not — a standard
     named placement like `Placement::Beside`, not `Placement::By` / `R-PCNBW`) and anchor above the
     ask-bar-plus-composer container (or the ask bar when present, composer otherwise), because `Placement::Below` can
     place a 1–3-row popover below the editor or directly over the editor when an ask bar is present.
   - **Popover helper (`FieldList` reuse vs local helper):** Either generalize
     `launcher/view/field_list.rs::FieldList<V>` into `components/` with content-width/capped-width support (if clean)
     or keep a compact ~70-line local popover helper in `direct_agent/` (matching `launcher/view/host_picker.rs`) —
     either way reusing `OptionRow` and `layers::Popover::floating` directly and preserving `follow()` + `scrolled_to`
     behavior across 1 Hz turn redraws. Log the choice as `DECISION`.
   - **Checkpoint Format 2 (`FORMAT_V2 = 2`) for mid-run `/clear`:** Because `AcpState`, `Call`, `Phase`, and
     `OutboundKind` carry `#[serde(deny_unknown_fields)]` and Format 1 shipped in `v0.47.0-rc.4`, writing a new
     `Call::ClearSession` / mid-run reset state under Format 2 (with untouched `v1/` goldens + new `v2/` goldens claimed
     via `[[owns]]` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`) guarantees older supervisors report
     `Stopped::NewerCheckpoint` (`R-HADPJ`) instead of `Stopped::Unusable` while every Format-1 host adopts cleanly
     forever (`R-AE47K`, `R-FTVTY`). Do **not** call `Rehydrate::Begin` before `session/new` answers (that would empty
     the transcript and detach viewers before `session/new` succeeds, contradicting the error-preservation rule);
     instead, clear transcript/`earlier_omitted`/`plan`/`open_tools`/`meta.commands` and swap the viewer broadcast
     channel (`R-05KGH`) in one step inside the `session/new` success handler only, reading pre-clear active
     model/effort from `self.state.meta.config_options` right before replacing `meta`.

### Repository-grounded outline and PR shape

Shape as a clean linear stack of 3–4 bite-sized PRs (avoiding churn):

1. **PR 1 — Wire protocol and helm attention (`farhelm-proto`, `farhelm-helm`):**
   - `crates/farhelm-proto/src/direct_agent.rs` and `crates/farhelm-proto/src/lib.rs`: add
     `DirectAgentInput::NewConversation`, update `every_input_variant_round_trips` and tag tests (`R-BXCXR`), bump
     `PROTOCOL_VERSION` (with its pinned version test).
   - `crates/farhelm-helm/src/attention.rs`: add `DirectInputTag::NewConversation`, returning `true` (counts as user
     attention, clearing blocked mark and withdrawing held ntfy alerts per approved `R-KAMR0` and `R-8XZ82`), and add
     unit tests.
   - Co-changed specs: `CONTRACT/session-status-row.md` (`R-KAMR0`), `CONTRACT/notifications-alerts.md` (`R-8XZ82`),
     `spec-lore/HISTORY.md`, `spec-lore/crates/farhelm-helm/src/session_list/HISTORY.md`,
     `crates/farhelm-proto/src/direct_agent/CONTRACT.md` (`R-MG4R6` + new rule),
     `crates/farhelm-helm/src/session_list/CONTRACT.md` (`R-X79PX`, summary and detail),
     `crates/farhelm-helm/src/session_list/INTERNALS.md` (`R-QFDQ8`), and `crates/farhelm-helm-client/CONTRACT.md`
     (`R-NVPBC` summary defect fix for `other` detach).
2. **PR 2 — Supervisor `/clear` (`NewConversation`) and Checkpoint Format 2 (`farhelm-supervisor`, `farhelm` e2e):**
   - `crates/farhelm-supervisor/src/direct_agent/` (`driver.rs`, `acp.rs`, `runtime.rs`, `checkpoint.rs`, tests, and new
     `tests/fixtures/direct-agent-checkpoint/v2/` goldens alongside untouched `v1/` goldens):
     - Pass `&self.plan` into `DirectAgentDriver::on_input`.
     - Implement `DirectAgentInput::NewConversation` on a separate mid-run reset path (never `Phase::Opening` /
       `DriverPhase::Starting` and never re-sending `plan.initial_prompt`), write-ahead checkpointed (`R-650Q4`) with
       delivery-loss warnings on broken stdin / unaccepted reconnect.
     - Refused with warning when turn running, permission pending, prompts queued, or not `Phase::Ready`.
     - Re-sends `adapter.session_meta(plan)`, re-applies Guarded if `plan.guarded` (failing per `R-3CZP5` if
       unguardable), re-applies pre-clear active model/effort, preserves any YOLO latch (`R-P951M`), keeps prior
       conversation & transcript on RPC error or missing `sessionId`, and on a new non-empty `sessionId` resets
       transcript/`earlier_omitted`/`plan`/`open_tools`/`meta.commands`, swaps the viewer channel (`R-ZE9PQ`,
       `R-05KGH`), and updates `state.session_id` for capture (`R-K32D7`, `R-A6JEC`, `R-F9K19`).
     - Bump written checkpoint format to Format 2 while decoding and adopting Format 1 goldens forever (`R-AE47K`).
     - Zero changes to `crates/agent-host`.
   - Co-changed specs & manifest: `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (add
     `"crates/farhelm-supervisor/src/service/status"` to `depends`; add `[[owns]]` claims for the new
     `crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v2/*` goldens matching `v1/*`; add new
     `NewConversation` rule; update `R-ZE9PQ`, `R-650Q4`, `R-A6JEC`, `R-3CZP5`, `R-N0Z5E` summaries and details),
     `crates/farhelm-supervisor/src/direct_agent/INTERNALS.md` (`R-05KGH`), and
     `crates/farhelm-supervisor/src/service/status/CONTRACT.md` (`R-BDDCN` detail).
   - Unit and e2e tests (`acp/tests.rs`, `runtime/tests.rs`, `checkpoint/tests.rs`, `e2e/direct_agents.rs`).
3. **PR 3 — GUI slash-command menu, footer readout, specs, docs, and `TODO.md` removal (`farhelm-gui`, `website`):**
   - `crates/gui/farhelm-gui/src/layers.rs`: add named `Placement::Above` / `Anchor::above()` (preferring above the
     anchor, falling back below only when it does not fit above) with unit test.
   - `crates/gui/farhelm-gui/src/direct_agent/` (`view.rs`, new `slash.rs` or helper module, `tests.rs`):
     - Text-derived slash parser/filter, built-in `/clear`, `/model`, `/effort` + `SessionMeta.commands`, in-place
       `/model ` and `/effort ` choice picker, `layers::Popover::floating` + `Anchor::above()` +
       `OptionRow::in_popover().compact()` anchored above composer and any pending Ask Bar, `focus::Mark` gating on user
       edits, `Up`/`Down`, plain `Tab` via `capture_action::<actions::FocusNext>`, `Enter`, `Escape` dismissal flag,
       forwarding unknown `/...` as `SendPrompt`, reusing `self.refusal` for local warnings (using
       `HostText`/`HostSentence` whenever quoting host/user text), setting `self.jump = true` on `/clear` (never
       unconditionally resetting `following = true` on `Snapshot`, preserving `R-Q76YA`), keeping unsent attachment
       chips intact on `/clear`, and escaping every host/agent string via `HostText`/`HostSentence`.
     - Show active model and effort alongside mode in `status_line_element()` (single-line, `· exp` preserved).
     - Comprehensive GUI tests in `crates/gui/farhelm-gui/src/direct_agent/tests.rs` (filtering, built-in before
       advertised order, `Up`/`Down`/`Tab`/`Shift+Tab`/`Enter`/`Escape`, mouse click keeping focus in editor per
       `R-1A6DV`, in-place choice picker for `/model` & `/effort`, `/clear` sending `NewConversation`, unknown `/foo`
       forwarding as prompt, Ask Bar non-occlusion and above-composer placement even for 1-row menus per `R-N40W8`,
       restored draft not auto-opening per `R-F8PMQ`, scrolled-up reattach snapshot keeping `following = false` per
       `R-Q76YA`, BiDi/zero-width escaping of command/choice/footer/accessible text per `R-67S0N`/`R-07RYQ`).
   - Co-changed specs, docs, and TODO:
     - `CONTRACT/direct-agents.md` (new approved slash-command rule), `CONTRACT/keyboard-focus.md` (approved `R-Y35VV`
       summary & detail update, plus `spec-lore/HISTORY.md` entry per `R-4DGJ9`),
       `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md` (`R-P8XKC` summary and detail, `R-67S0N`),
       `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` (`R-7Q1B1` detail + new slash popover rule).
     - `website/src/content/docs/docs/using/work-in-a-session.mdx`,
       `website/src/content/docs/docs/using/keyboard-shortcuts.mdx` (update ACP shortcuts table & status line), and
       `website/src/content/docs/docs/using/session-list.mdx` (lines 64–66, adding `/clear` to direct-agent attention
       actions per `R-KAMR0`/`R-8XZ82`).
     - Remove the covered `TODO.md` entry in this final code PR, and include changelog fragments per `AGENTS.md`,
       "Changelog fragments".

## Scope reassessment

Before implementing a substantial departure from the outline above, run a fresh-context review at the executing
session's own model and effort using the charter below verbatim. Supply the original request, decisions, outline,
current diff, and proposed departure (what changed, why it is necessary, and which simpler alternative was ruled out). A
new parser, installation registry, recovery protocol, or compatibility layer can signal such a departure, and so can a
new mechanism that does the job of an existing one or a generalization the outline did not plan. A close
reuse-versus-duplication call that planning did not foresee is a routine fork when every option stays within the agreed
scope: decide it after the reassessment and log it as `DECISION`. Repeated corrective reviews of the same component also
require reassessing its necessity before another repair round. Give any same-model sub-agent bounded units within the
outline; unapproved new mechanisms are outside its task. If discovered mid-unit, leave that part unimplemented and
report the dependency back, with checks and incomplete work stated honestly.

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

## The checkout

This goal runs inside a checkout of `scode/farhelm`, identified by any remote pointing at GitHub repository
`scode/farhelm` (comparing host, owner, and name, SSH or HTTPS, with or without `.git`). The checkout is the nearest Git
worktree or jj workspace containing the session's working directory (a `.git` file counts as well as a `.git`
directory); an enclosing checkout is never tried after the nearest one fails. Confirm this first before the resume
protocol. If the nearest checkout is not `scode/farhelm`, stop before writing anything (no log, no edits) and report the
mismatch. Every repository path in this goal file is relative to the root of the checkout the executing session runs in.

## Resume protocol

Right after confirming the checkout, resolve the plan's working log by rule (`plans/.agents/outside-files.md`, "Files
outside the repository"): run `cargo xtask records path plan/acp-slash-commands` from the executing checkout root and
use `<record-dir>/log.md`. Invoke the `agent-resumeable` skill with that `log.md` path. If `log.md` already exists, read
it in full and cross-check it against reality (VCS state, open `plan/acp-slash-commands/*` PRs, and any `## Decisions`
entries appended to this plan file) before resuming where the previous session left off; if it does not exist, start
fresh. Follow `plans/.agents/executing.md`, "Executing one plan", for record pushes, resume check, and closing.

## Execution mode

**No-workhorse mode** (explicitly selected for this plan). Do not send any unit of your own decomposition to a weaker
model or a lower effort than your own. Do not invoke, load, or follow `scode-galaxy-brain` or `scode-model-routing` at
any point; if `scode-galaxy-brain` is already active when this run starts, this explicit no-workhorse choice is the
instruction to stop it.

Same-model sub-agents at your own model and effort are allowed at your judgment when they help finish sooner without
costing quality (using separate worktrees or jj workspaces if concurrent writers might conflict, while you own the
`jjstack` stack and every PR). The sub-agents required by `plans/AGENTS.md`, "Sub-agents this file requires" (the resume
check, the cold reads of any Blocked question and of the delivery report, and the mandatory spec-compliance reviews at
steps 8 and 11 of `plans/.agents/executing.md`), are exempt from any restriction on delegation and run as fresh-context
read-only native sub-agents on your own model. The per-PR review gate keeps the exact model and effort demanded below,
and the scope reassessment review runs at your own model and effort. When a demanded model is unavailable natively, use
`$scode-harness-shellout` for launch mechanics.

## PR discipline

- Build a linear stack of reviewable draft PRs using the `jjstack` skill on top of `main@origin` (or the plan's own open
  `plan/acp-slash-commands/*` PRs when resuming, never another plan's PRs), per `plans/.agents/executing.md`, "Executing
  one plan".
- Name bookmarks `plan/acp-slash-commands/<nn>-<short-name>`.
- Keep every PR a **draft**; never mark a PR ready and never merge.
- Before every push of a plan bookmark, run `queue status` and confirm the line still carries your claim id, then push
  the records (`plan/acp-slash-commands` and `executor`) before pushing the bookmark (`plans/.agents/executing.md`, step
  9).
- Restructure commits in the stack rather than stacking corrective commits on top, including any open PRs built by an
  earlier run of this plan.
- Never edit anything under `plans/` in code PRs.
- Follow `AGENTS.md`, "Conventional Commits", "Changelog fragments", and "Tests and validation" (plus
  `.agents/validation.md` and `.agents/test-evidence.md`). Run `python3 -B scripts/spec-for check` before creating or
  updating any PR that edits a spec file or rule-ID citation.
- Remove the covered `TODO.md` entry in the last code PR.

## Review gate

Before finishing any PR in the stack, run an independent review with a **single fresh-context `gpt-6.2-sol` agent at
`high` reasoning effort** (explicit demand — never substitute a weaker model or lower effort; launch natively if
supported or via `$scode-harness-shellout` without hardcoding a CLI command here). Give the reviewer the full charter
below, the executing checkout root, the exact commit range or bookmark to review, and a private findings file in your
scratch directory; give it none of the executing session's conversation:

> Review the PR's changes for general correctness (bugs, unhandled cases, broken invariants, wrong behavior against the
> goal's acceptance criteria), design (whether the shape of the change fits the codebase and the goal, and whether a
> simpler shape would), and idiomatic code for the languages involved; report findings to a named file, most severe
> first, with the file, the quoted code, what is wrong, and the smallest fix; edit nothing and touch no VCS state.

Address every valid finding in the stack before moving on. Remember this gate runs **in addition to** the mandatory
spec-compliance review in `plans/.agents/executing.md`, steps 8 and 11.

## Resource watchdog

Right after the resume protocol and before any delegation or heavy build, start the `scode-build-goal` skill's resource
watchdog (`scripts/watchdog` next to `scode-build-goal`'s `SKILL.md`, resolved via `realpath`) to monitor memory and
disk for the rest of the run:

- **What it watches:** Status file at `farhelm-plan-acp-slash-commands-watchdog.json` in the parent directory of the
  executing checkout (never inside the `plan/acp-slash-commands` record directory, per
  `plans/.agents/outside-files.md`). Pass `--path` for the executing checkout root, `$HOME`, `/tmp`, the directory
  holding the status file, your scratch directory, and any worktree/build directory on another filesystem. Sampling
  interval: 60 seconds, with the script's default thresholds (disk under 5 GiB free or under 25% on volumes <20 GiB, or
  under 10% while <20 GiB; memory/cgroup under 10% available while <4 GiB).
- **Claude Code:** Run `watchdog observe --status <file>` under the Monitor tool and
  `watchdog sample --status <file> --path <dir>...` under a second Monitor at the maximum 30-minute timeout; keep both
  in step and run `check` after re-arming.
- **Codex:** Arm `watchdog observe --status <file> --exit-on-event` first, then `watchdog sample ...`, as two separate
  runs via `skillette-codex-wake-on-exit`, then run `check`. On exit 10, acknowledge, re-arm observer (and restart
  sampler on `STALE`), run `check`, and act.
- **Verification:** Once per session before starting the real monitors, verify the delivery mechanism on throwaway
  status files in your scratch directory with `--interval 5` (`--synthetic-alert`, killing the sampler `pid`, and
  `--stall-after 2` for `STALE`), then stop the throwaway runs.
- **Fallback:** If the harness has neither mechanism or verification fails, log that, run `sample` as a plain background
  process, and rely on `watchdog check --status <file>` before every workload launch and at natural boundaries. Without
  `deno`, pause launches until installed.
- **Acting on it & lifecycle:** On `ALERT`/`WORSE` or failing `check`, pause launches, reclaim owned worktrees/caches,
  and resume only once `check` passes (or record as a blocker if nothing owned can free enough). On `STALE`/`ERROR`/dead
  sampler, stop any hung sampler (`pid` in status file) and restore monitoring before launching. Record handles, watched
  paths, and mechanism in `log.md`; stop owned monitors on close.

## Decision logging

Log consequential design or implementation decisions in `log.md` as they happen with a scannable `DECISION` label,
stating the alternatives considered and why you picked the chosen path.

## Unattended fallback

Resolve routine implementation forks within the agreed scope and log consequential ones as `DECISION`. Remove
unnecessary planner-invented machinery when the requested behavior and repository constraints still hold.

Never ask the maintainer anything in conversation — not a direct question, not a harness question tool prompt, not an
optional "want me to also…?" offer (`plans/AGENTS.md`, "Unattended means no questions"). Every fork either stays within
settled decisions and specs (decide, log as `DECISION`, carry on) or requires a decision only the maintainer can make (a
material scope expansion, weakened guarantee, omitted required behavior, any need to touch `crates/agent-host` or its
protocol, or an unapproved change to a root product rule or approval-conditioned rule), in which case push consistent
work and **block** per `plans/.agents/executing.md`, "Executing one plan", step 10. Things the maintainer should know
and possible follow-ups go into the delivery report as statements, never as questions or blocks.

## Done criterion

The goal is achieved when a linear stack of draft `plan/acp-slash-commands/*` PRs exists on top of `main@origin`, every
PR has passed its `gpt-6.2-sol` high review gate and the required validation, every planned spec edit, manifest fix, and
the `TODO.md` removal are included, and the latest `## Decisions` entry (if any) is satisfied. Running the whole-stack
spec-compliance review and delivering the report are the executor's closing steps (`plans/.agents/executing.md`, steps
11–12), not part of this goal.

## Spec compliance

Execution must run the mandatory spec-compliance review (`.agents/spec-compliance-review.md`) on every PR that edits a
spec file and on the whole stack before delivery (`plans/.agents/executing.md`, steps 8 and 11). Any rule change not
listed under **Must change** below, if it needs the maintainer (`.agents/spec-compliance-review.md`, "Rules that need
the maintainer"), is a block (step 10).

### Must honor

- `R-GHG95`, `R-BHMV9`, `R-62WE3`, `R-AF6SM` (`crates/farhelm-proto/CONTRACT.md`), `R-W3HK1`, `R-77XBE`, `R-7KWMV`
  (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`), `R-D8EV6` (`crates/farhelm-proto/src/grid/CONTRACT.md`),
  `R-HECB1`, `R-JS9B1`, `R-5V0X2` (`CONTRACT/durability-and-upgrades.md`): bump `PROTOCOL_VERSION` for
  `DirectAgentInput::NewConversation`, keep wire messages protocol-neutral and bounded, and add no cross-version decode
  shims.
- `R-BXCXR` (`crates/farhelm-proto/src/direct_agent/INTERNALS.md`): cover `NewConversation` in proto round-trip tests
  and `attention.rs::DirectInputTag`.
- `R-6A50T` (`crates/farhelm-proto/src/direct_agent/CONTRACT.md`): catch-up snapshots after `/clear` stay flat, bounded,
  and carry only the new conversation's state.
- `R-4DZA6`, `R-G31KT` (`crates/farhelm-helm/src/sessions/CONTRACT.md`), `R-1RGP7` (`crates/farhelm-proto/CONTRACT.md`),
  `R-1CJ8X`, `R-7GK73` (`crates/farhelm-helm/src/session_list/INTERNALS.md`), `R-JGNN8`
  (`CONTRACT/notifications-alerts.md`): helm relay inspects only the `t` tag on direct-agent inputs and routes attention
  through `attention::terminal_input`.
- `R-AE47K`, `R-HADPJ` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), `R-FTVTY`
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), `R-A2BX8`, `R-ZD671`, `R-6TQQR`
  (`SHARED/running-sessions.md`), `R-5519D` (`CONTRACT/durability-and-upgrades.md`): keep Checkpoint Format 1 readable
  and adopted forever with `v1/` goldens untouched; write Format 2 (`FORMAT_V2 = 2`) with `v2/` goldens for new
  serialized `/clear` state; keep `crates/agent-host` and its protocol completely untouched.
- `R-W7G0Z`, `R-Y27QW`, `R-P62NG` (`CONTRACT/session-creation.md`), `R-JE2Q9` (`CONTRACT/harness-antigravity.md`),
  `R-EY9J7` (`crates/gui/farhelm-gui/src/launcher/CONTRACT.md`): never re-send `plan.initial_prompt` on `/clear`.
- `R-N0Z5E`, `R-8SQ2T` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), `R-BDDCN`
  (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`), `R-NDD3T` (`CONTRACT/session-status-row.md`), `R-158VX`
  (`CONTRACT/session-creation.md`), `R-8TS0Q` (`CONTRACT/session-list.md`), `R-5SAXR`
  (`CONTRACT/notifications-alerts.md`): keep mid-run `/clear` separate from `DriverPhase::Starting` / `Phase::Opening`;
  stay `Idle`, emit no `CheckoutPrep` stderr or `ENDED_BEFORE_OPENING`, avoid `Idle → Running → Idle` flicker, and warn
  without failing the session if `session/new` errors.
- `R-3CZP5`, `R-A6JEC` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), `R-FFRWB`, `R-30RW7`
  (`crates/farhelm-supervisor/src/service/status/CONTRACT.md`), `R-X3YRS`, `R-P951M`, `R-9K96Q`, `R-XJB4D`
  (`CONTRACT/session-status-row.md`): re-apply Guarded mode on `/clear` for Guarded launches (failing per `R-3CZP5` if
  unguardable) and keep any existing YOLO latch across `/clear`.
- `R-HCKBW`, `R-D4659`, `R-PS4ZX`, `R-2G0T3` (`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`), `R-QNCX4`
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`): refuse `/clear` with a warning while busy/waiting/queued
  or not ready without detaching; checkpoint urgently on user input.
- `R-K32D7` (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), `R-F9K19`
  (`crates/farhelm-supervisor/src/service/core/CONTRACT.md`), `R-75ND8`, `R-3VMY2`, `R-4JAN2`, `R-H4XZZ`, `R-BPTZ2`,
  `R-Q6EV7`, `R-S249S` (`CONTRACT/sessions-restart.md`), `R-MQYER`
  (`crates/farhelm-supervisor/src/service/CONTRACT.md`): update `state.session_id` only from a non-empty `sessionId`
  returned by `session/new`, commit for Restart when `can_continue()`, keep `continues_none` untouched, and emit
  `SessionsChanged`.
- `R-ANJE2`, `R-035YF`, `R-WZ1M0`, `R-2353K`, `R-ZWYMS` (`CONTRACT/agent-integration.md`), `R-C30Z4`, `R-X38P6`,
  `R-CGZ9J` (`CONTRACT/harness-antigravity.md`): re-send `plan.system_prompt_append` via `adapter.session_meta(plan)` on
  `/clear`'s `session/new`.
- `R-SEM24`, `R-X68AF`, `R-4WQD3` (`CONTRACT/session-status-row.md`), `R-5T2HF`, `R-0QZ1T`
  (`crates/farhelm-proto/CONTRACT.md`): keep launch-time provenance on the session row/details bar untouched while
  showing live model/effort in the direct-agent footer.
- `R-1A6DV`, `R-ZXHK1`, `R-NJES0`, `R-XWXS5`, `R-CEG08` (`crates/gui/farhelm-gui/src/components/CONTRACT.md`),
  `R-4J7VJ`, `R-04M12` (`CONTRACT/desktop-chrome-and-ui.md`): reuse `OptionRow` inside `layers::surface(cx)` with
  `theme.rs` tokens, accessible roles/labels, hover help outside panels, and `activate_on_click`.
- `R-TVR0D` (`CONTRACT/direct-agents.md`), `R-07RYQ` (`CONTRACT/security.md`), `R-67S0N`
  (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-7KPFS`, `R-BHA03`, `R-N9C6S`, `R-95RYK`
  (`crates/gui/farhelm-gui/src/components/CONTRACT.md`), `R-BN9KY` (`CONTRACT/global.md`): escape every host/agent
  string (commands, choices, descriptions, IDs, footer, warnings, tooltips, accessible names) via `HostText` /
  `HostSentence`.
- `R-3G09N`, `R-BB5SS`, `R-MRDFC`, `R-RWZ0K`, `R-X9JFN`, `R-SH3DN`, `R-Z0P6X`, `R-X7RG1`, `R-35JH4`, `R-9B0KF`
  (`crates/gui/farhelm-gui/src/layers/CONTRACT.md`): use `layers::Popover::floating` anchored to an element with the
  user edit's `focus::Mark`, drill down choices in place (no nested popover), never auto-open on remount (`R-F8PMQ`).
- `R-N40W8` (`CONTRACT/direct-agents.md`), `R-G9KB0` (`CONTRACT/helm-connection.md`), `R-K1HWE`
  (`crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`): anchor the slash menu above any pending Ask Bar so
  permission details and options are never occluded while `Alt+1/2/3` remain active.
- `R-ATSYP`, `R-DBDAA`, `R-REG31`, `R-7Q1B1`, `R-W4PPP`, `R-Y35VV`, `R-RBT5F`, `R-F8PMQ`, `R-1S9PD`, `R-Q76YA`
  (`CONTRACT/direct-agents.md`, `CONTRACT/keyboard-focus.md`, `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md`):
  preserve empty-editor `Escape` queue/turn cancel, `R-REG31` post-close guard, `Shift+Tab` reach to `Transcript`,
  untouched drafts across metadata updates, `keep_draft` on command execution, and scrolled-up `following = false`
  across ordinary reattach snapshots (using `self.jump = true` on `/clear` + clamp-to-bottom).
- `R-HD5JQ` (`CONTRACT/session-view.md`), `R-X7A0R`, `R-Q52B9`, `R-XJGTX` (`CONTRACT/direct-agents.md`,
  `crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-G77EW`, `R-E29QB`, `R-869QJ`, `R-WQ1JJ`, `R-7V91N`
  (`CONTRACT/terminal-core.md`): keep footer single-line with `· exp`, confine slash commands to direct-agent surfaces,
  keep Shift+Enter newline insertion and terminal text-size scaling.
- `R-48XTJ`, `R-4DGJ9`, `R-QDBET`, `R-5HAG9` (`INTERNALS.md`), `R-MVNCQ`
  (`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`), `R-CR9TC`
  (`crates/farhelm-supervisor/src/direct_agent/INTERNALS.md`), `R-0GZCQ`, `R-B9WN9` (`CONTRACT/global.md`), `R-SAMRN`,
  `R-VZ0AB` (`crates/gui/farhelm-gui/INTERNALS.md`), `R-4K6V3`, `R-8MRC4`, `R-G645K` (`crates/gui/INTERNALS.md`),
  `R-AMSNJ`, `R-J71VR`, `R-GTEKC` (`crates/gui/farhelm-gui/src/focus/CONTRACT.md`): protocol-neutral GUI/runtime code,
  domain-based element IDs, no `text!` in iterators, and `spec-lore/HISTORY.md` updated for `R-KAMR0`/`R-8XZ82`.

### Must change

1. **New rule in `CONTRACT/direct-agents.md`** (under **The surface**) — **maintainer-approved at planning**
   - **Current text:** No current rule.
   - **Approved new text (summary):**
     `Typing / at the start of a single-line prompt opens a non-focusing command menu above the editor (and above any pending ask bar) with built-in commands (/clear, /model, /effort) and any commands the agent advertises, navigable by Up/Down, Tab, Enter and Esc (Esc closes the menu without clearing the draft or cancelling a turn); the status line shows the active model and effort alongside the mode when advertised (command behavior in detail).`
   - **Detail:** `/clear` while idle starts a fresh conversation on the running agent (clearing the transcript and
     updating the conversation Restart resumes when the agent supports continuing), `/model` and `/effort` change the
     session's advertised configuration options, and an unrecognized `/command` submitted with `Enter` is forwarded as a
     normal prompt.
2. **`R-KAMR0`** (`CONTRACT/session-status-row.md`) — **maintainer-approved at planning** _(record in
   `spec-lore/HISTORY.md` per `R-4DGJ9`)_
   - **Current text (summary):**
     `The blocked mark clears when the user switches to the session or acts in its terminal (a directly integrated agent's prompt, answer or cancel included), or when the session stops, restarts, ends, is replaced, deleted or unlisted (details in detail).`
   - **Approved new text:** Add `or conversation clear` alongside `prompt, answer or cancel` in summary and detail
     (keeping mode and setting changes non-clearing).
3. **`R-8XZ82`** (`CONTRACT/notifications-alerts.md`) — **maintainer-approved at planning** _(record in
   `spec-lore/HISTORY.md` per `R-4DGJ9`)_
   - **Current text (detail excerpt):**
     `For a directly integrated agent, sending a prompt, answering a permission question or cancelling the turn counts as typing into its terminal, and a key, click or scroll inside its waiting direct-agent surface counts the same way; changing its mode or a setting such as its model does not.`
   - **Approved new text (detail excerpt):** Add `or clearing the conversation` alongside
     `sending a prompt, answering a permission question or cancelling the turn` (while `/model` and `/effort` stay
     non-attention).
4. **`R-Y35VV`** (`CONTRACT/keyboard-focus.md`) — **maintainer-approved at planning** _(record in `spec-lore/HISTORY.md`
   per `R-4DGJ9`)_
   - **Current text (summary):**
     `While a terminal has focus, Tab, Escape, Enter and ordinary keys go to its program, even while an item waits; a waiting item takes none of a directly integrated agent's prompt editor's keys either (its own ask bar aside: R-N40W8).`
   - **Current text (detail excerpt):** `Tab is not among them: as in any text field, it moves focus.`
   - **Approved new text (summary):**
     `While a terminal has focus, Tab, Escape, Enter and ordinary keys go to its program, even while an item waits; a waiting item takes none of a directly integrated agent's prompt editor's keys either (its own ask bar and open slash-command menu aside: R-N40W8 and the direct-agents slash-command rule).`
   - **Approved new text (detail excerpt):**
     `Tab is not among them: as in any text field, it moves focus, except that plain Tab completes the highlighted choice while the surface's slash-command menu is open.`
5. **`R-X79PX`** (`crates/farhelm-helm/src/session_list/CONTRACT.md`) and **`R-QFDQ8`**
   (`crates/farhelm-helm/src/session_list/INTERNALS.md`) — **module edits (matching approved `R-KAMR0`/`R-8XZ82`)**
   - Classify `NewConversation` / `new_conversation` alongside prompt, permission answer, and cancel as counting as
     attention in both summary and detail of `R-X79PX` and in `R-QFDQ8` (leaving `set_config_option` and `set_mode`
     non-counting), and record the reconciliation in `spec-lore/crates/farhelm-helm/src/session_list/HISTORY.md` beside
     `spec-lore/HISTORY.md`.
6. **`crates/farhelm-proto/src/direct_agent/CONTRACT.md`** (`R-MG4R6` summary and detail + new rule) — **module edit**
   - Document `DirectAgentInput::NewConversation` as a protocol-neutral viewer input requesting a fresh conversation on
     the running agent.
7. **`crates/farhelm-helm-client/CONTRACT.md`** (`R-NVPBC`) — **wording defect fix**
   - **Current text (summary):**
     `The desktop app reattaches after a replaced or taken_over detach and stops on a stall or a closed tab, on terminal and direct-agent streams alike.`
   - **New text (summary):**
     `The desktop app reattaches after a replaced, taken_over or other detach and stops on a stall or a closed tab, on terminal and direct-agent streams alike.`
8. **`crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`** (manifest + new rule + `R-ZE9PQ`, `R-650Q4`, `R-A6JEC`,
   `R-3CZP5`, `R-N0Z5E`), **`INTERNALS.md`** (`R-05KGH`), and
   **`crates/farhelm-supervisor/src/service/status/CONTRACT.md`** (`R-BDDCN`) — **module edits**
   - Add `"crates/farhelm-supervisor/src/service/status"` to `depends` and `[[owns]]` claims for
     `crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v2/*` goldens in `CONTRACT.md`.
   - Add a rule stating the mid-run `NewConversation` contract (preconditions/refusals, instructions preserved,
     `initial_prompt` never re-sent, Guarded re-applied and fatal per `R-3CZP5` if unguardable, active model/effort
     re-applied, YOLO latch kept per `R-P951M`, transcript/plan/viewer-channel reset only on new non-empty `sessionId`,
     RPC error warns and preserves current conversation, Checkpoint Format 2 with Format 1 preserved).
   - Update `R-ZE9PQ` and `R-05KGH` to include `/clear` (`NewConversation`) as a viewer-reset cause; update summary and
     detail of `R-650Q4` (write-ahead checkpointing and loss notices for `NewConversation`), `R-A6JEC` (mid-run
     `NewConversation` capture/settings), `R-3CZP5` (`/clear` keeps any YOLO latch and guards the new conversation), and
     `R-N0Z5E` (plus `R-BDDCN` detail) to cover mid-run Guarded failure on `/clear` (`Error` with
     `ended_before_opening = false`) and `Idle` status while clearing.
9. **`crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md`** (`R-P8XKC`, `R-67S0N`) and **`INTERNALS.md`** (`R-7Q1B1`
   - new rule) — **module edits**
   * Update `R-P8XKC` (summary and detail) to mention slash-command / menu selection and empty-editor ask-bar `Enter`
     beside `Shift+Enter`.
   * Update `R-67S0N` detail to include slash-command menu items, advertised config choices, their accessible names and
     hover help, and status-line model/effort text.
   * Update `R-7Q1B1` detail to state plain `Tab` completes the highlighted choice while the slash-command menu is open
     and moves focus once closed (`Shift+Tab` stays unintercepted for `Transcript`).
   * Add an internals rule for the slash-command floating popover lifecycle (`layers::Popover::floating`,
     `Anchor::above()`, `OptionRow`, anchor above composer and Ask Bar, user-edit `focus::Mark`, in-place choice
     drill-down, `Up`/`Down`/`Tab`/`Shift+Tab`/`Enter`/`Escape` behavior).

### Concern answers

- **`R-3BX7G` (supervisor wire):** **Yes** — adds `DirectAgentInput::NewConversation` and bumps `PROTOCOL_VERSION`.
  Opened `crates/farhelm-proto/CONTRACT.md`, `crates/farhelm-proto/src/direct_agent/CONTRACT.md`,
  `crates/farhelm-helm/src/sessions/CONTRACT.md`, `CONTRACT/durability-and-upgrades.md`.
- **`R-6D400` (terminal/agent host wire & checkpoints):** **Yes (supervisor opaque checkpoint only)** — zero changes to
  `crates/terminal-host` or `crates/agent-host` wire frames (opened `crates/agent-host/CONTRACT.md`); supervisor
  introduces Checkpoint Format 2 inside agent-host's existing opaque checkpoint slot while preserving Format 1 forever
  (`R-AE47K`).
- **`R-RDJKN` (release site / web):** No — docs pages only (`work-in-a-session.mdx`, `keyboard-shortcuts.mdx`).
- **`R-ZM4W8` (persisted state):** No database schema/default changes (`sessions.conversation_id` uses existing column);
  host checkpoint compatibility covered under `R-6D400`/`R-QMPWJ`.
- **`R-QMPWJ` (running sessions):** **Yes** — older running agent hosts carry Format-1 checkpoints (`R-AE47K`), a
  supervisor restart mid-`/clear` must adopt cleanly, and `/clear` updates the conversation resumed by Restart
  (`R-A6JEC`, `R-F9K19`). Opened `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md`,
  `crates/farhelm-supervisor/src/service/core/CONTRACT.md`, `crates/farhelm-supervisor/src/service/status/CONTRACT.md`.
- **`R-C5698` (installer / updater layout):** No.
- **Path-independent checklist:**
  - Wire/persisted/snapshot format: **Yes** (`DirectAgentInput::NewConversation`, `PROTOCOL_VERSION` bump, Checkpoint
    Format 2 with `v2/` golden blobs beside untouched `v1/` goldens).
  - Restart survival / running session after update: **Yes** (Format-1 adoption, mid-`/clear` supervisor restart, YOLO
    latch retention across `/clear`, updated Restart capture; manifest fix adds `service/status` to `depends`).
  - Installer/updater/Mac bundle/release site: No.
  - Agent CLI surface / terminal agent view: No.
  - Outbound connection / credential / trust decision / destructive action: **Yes** (`/clear` resets the active
    conversation context; guarded to idle + `Ready`, refused while busy/waiting/queued).
  - Per-harness or per-provider branch outside `AGENTS.md`, "Code rules": No — `/mode` is excluded and all slash-menu
    and `NewConversation` wiring is protocol-neutral.

## Release note

No release note needed.

## Decisions

### 2026-12-11: answer to a blocked question

The question, as the executor put it:

> Blocked on 2026-12-11 (claim 0730f8).
>
> ### How long should a `/model` or `/effort` choice last in an Antigravity (ACP) session?
>
> This plan adds a slash-command menu to Antigravity (ACP) sessions in the desktop app: `/clear` starts a fresh
> conversation in the running agent, and `/model` and `/effort` change the agent's model and reasoning effort while it
> runs. All three PRs are built, reviewed and pushed as drafts. They wait on one question the product rules do not
> answer.
>
> Until now nothing in the desktop app could change a direct agent's model or effort after launch, so the question never
> came up. As built, a choice made with `/model` or `/effort` lasts for the agent's run, and a `/clear` keeps it. A
> Restart starts the agent again with the model and effort the session was launched with, and Restart with opens on
> those launch settings rather than on the last `/model` or `/effort` choice.
>
> Part of this was already settled in the plan you approved: a line in its spec-compliance section keeps the session
> row's hovers, its agent mark's full launch command and the details bar on the launch's model, effort and mode, and
> shows the live model and effort only in the session's status line. What no rule says yet is how long a choice lasts,
> and what Restart does with it. The approved slash-command rule (R-QHC43, in the direct-agents part of the spec) says
> only that `/model` and `/effort` "change the session's advertised configuration options". The spec review counts that
> as a missing product rule, which needs your decision.
>
> Options:
>
> - **A. Keep it as built, and state it.** Add to R-QHC43's detail: "A `/model` or `/effort` choice lasts for the
>   agent's run and survives `/clear`; Restart starts again from the launch's model and effort." The row's permission
>   hovers and the details bar (R-X68AF) and the agent mark's full launch command (R-SEM24), which both name "the model,
>   effort and mode its protocol applies", would instead say "the model, effort and mode Farhelm applied at launch",
>   which is what the plan already keeps them showing. Only rule text and a test that Restart returns to the launch's
>   model and effort change; the behavior stays as built and the plan then delivers. A user who wants a different model
>   after a Restart picks it in Restart with, which already offers the launch settings to change. The cost: a user who
>   switched models with `/model` and then restarts may be surprised to be back on the launch's model.
> - **B. Carry the choice across Restart.** Restart would start the agent with the model and effort last chosen, and the
>   row's hovers and the details bar would show those instead of the launch's. That is probably what a user who switched
>   models expects. It reverses part of what the plan settled, and needs new work: the session's recorded launch
>   settings would change during a run, and it raises follow-on questions (what Restart with offers as its default, and
>   what happens when the agent no longer offers the chosen model). It is better as a follow-up plan than squeezed into
>   this one.
>
> A middle way, where Restart goes back to the launch's settings but the row and details bar show the live model, is not
> offered: it would reverse the same settled part as B while still surprising the user on Restart.
>
> The desktop app's documentation page on working in a session already describes the behavior as built; under B it would
> change along with the code.
>
> Recommendation: A now, with B as a follow-up TODO if you want choices to stick. A matches how a session's other launch
> settings behave today and what the plan already settled, keeps this plan's scope, and the rule text can change later
> with B.

The maintainer's answer:

The landing monitor answered this block on the maintainer's behalf, under `plans/.agents/landing.md`, "Answering
blocks". If the maintainer later decides differently, that is a follow-up, not a reason to stop this plan.

Take option A: keep the behavior as built, and state it in the rules.

- A `/model` or `/effort` choice lasts for the agent's run and survives `/clear`. Restart starts the agent again with
  the model and effort the session was launched with, and Restart with opens on those launch settings.
- Add that sentence to the detail of the approved slash-command rule (R-QHC43), as the question words it.
- Reword the session row's permission hovers and details bar rule (R-X68AF) and the agent mark's full launch command
  rule (R-SEM24) from "the model, effort and mode its protocol applies" to "the model, effort and mode Farhelm applied
  at launch", which is what the plan already keeps them showing. The live model and effort stay in the session's status
  line only, as the plan settled.
- Add a test that a Restart after a `/model` or `/effort` choice starts again from the launch's model and effort, if one
  does not already exist.
- Record the change in `spec-lore/HISTORY.md` with the rest of this plan's rule edits, then deliver.

Carrying a choice across Restart (option B) is not part of this plan. The landing monitor records it as a decision to
revisit in TODO.md, so the maintainer can ask for it as a follow-up plan.
