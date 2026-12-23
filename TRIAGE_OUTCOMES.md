# Triage outcomes

## trailing-acp-overlong-tool-call-dropped.md

- Outcome: `fix spec+code`
- Assessment: Partly correct on `main` (`649b5362`). The `session/load` >4 MiB response wedge sub-part was already fixed
  in `#5616` (`00680fbf3`). The primary live-session bug remains: when a `session/update` notification
  (`tool_call`/`tool_call_update`, e.g., a whole-file diff on a ~2+ MiB file) exceeds `MAX_PARTIAL` (4 MiB),
  `is_notification_head` returns `true` and `AcpDriver::on_dropped` (`acp.rs:4745-4758`) does nothing, letting a
  subsequent `session/request_permission` approve with empty or stale details.
- Decision: Maintainer chose "Fix all 4 with a unified lost-tool-state guard + field-by-field parsing" on Q6
  (`fix spec+code` for this item): preserve `#5616`'s `session/load` and already-pending-prompt handling while
  activating the unified lost-tool-state guard when a >4 MiB notification is dropped in a live session, and update
  `R-2G0T3`.
- Completion criteria: Update `AcpDriver::on_dropped` (`crates/farhelm-supervisor/src/direct_agent/acp.rs`) so dropping
  a >4 MiB notification during live operation (`Phase::Ready`, outside `session/load` replay) activates the unified
  lost-tool-state guard (invalidating kept actions and cancelling follow-up permission requests for calls not freshly
  established after the drop) while keeping `#5616`'s behavior for `session/load` and already-pending prompts. Update
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-2G0T3`) to state this rule and add unit tests.
- Execution: planned in `plans/queue/acp-overlong-tool-call-guard.md`

## trailing-acp-max-open-tools-eviction-forgets-action.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. Evicting the oldest running call past
  `MAX_OPEN_TOOLS = 256` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:4027-4053`) removes it from
  `self.state.calls` without recording that an active call was forgotten, so a later `session/request_permission` treats
  it as a fresh call with empty details and allows approval.
- Decision: Maintainer chose "Fix all 4 with a unified lost-tool-state guard + field-by-field parsing" on Q6
  (`fix spec+code` for this item): engage the unified lost-tool-state guard whenever a running call is evicted past
  `MAX_OPEN_TOOLS` and document it in `R-2G0T3`.
- Completion criteria: When `remember_call` (`crates/farhelm-supervisor/src/direct_agent/acp.rs`) evicts a still-running
  call past `MAX_OPEN_TOOLS`, engage the unified lost-tool-state guard (persisting it across restarts via checkpoint
  format bump if the unified guard is persisted, per `R-AE47K`) so permission requests for calls not freshly established
  after eviction are cancelled rather than approved with empty details. Update
  `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` (`R-2G0T3`) and add unit tests.
- Execution: planned in `plans/queue/acp-max-open-tools-eviction-guard.md`

## trailing-acp-permission-ignores-raw-input-meta.md

- Outcome: `fix spec`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `AcpDriver` deliberately ignores `rawInput` and
  `_meta` in permission requests (`acp.rs:1088-1096, 5301-5303`), matching `R-2G0T3`'s statement ("Only the display
  fields ACP defines count (the title, content and locations); `rawInput` and `_meta` never do"), but `R-2G0T3` omits
  the rationale and explicit accepted-gap statement explaining why.
- Decision: Maintainer chose "Fail closed on Guarded `/clear` gaps (#16) & record `rawInput`/`_meta` rationale in spec
  (#24)" on Q7 (`fix spec` for this item): document the rationale and accepted gap directly in `R-2G0T3`.
- Completion criteria: Update `R-2G0T3` in `crates/farhelm-supervisor/src/direct_agent/CONTRACT.md` to explain why
  `rawInput` (agent-private schema that cannot be rendered faithfully) and `_meta` (vendor metadata routinely sent
  alongside standard display fields) are ignored, explicitly stating as an accepted gap that parameters placed solely in
  `rawInput` or `_meta` are not shown before Allow.
- Execution: planned in `plans/queue/acp-raw-input-meta-spec-rationale.md`

## trailing-config-bundle-unbounded-snapshot-brick.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. An imported bundle under
  `MAX_DATABASE_BYTES = 128 MiB` (even <100 KiB compressed) can decode collections exceeding
  `UI_CHANNEL_MAX_MESSAGE = 64 MiB`, causing `ServerMessage::Snapshot` to exceed the desktop UI channel frame cap and
  permanently brick the desktop UI across restarts until manual SQLite edits. Separately, `decode_templates`
  (`crates/farhelm-helm/src/store/config_bundle.rs:2249-2308`) skips non-grandfathered template invariants
  (`TEMPLATE_FIELDS_CAP`, prompt/permission/wrapper checks, placement exclusivity) and `imported_template` (`3016-3030`)
  can create impossible dual-placement templates via `manifest.local_host_templates`.
- Decision: Maintainer chose "Fix both: snapshot cap + template invariants (#30) and import generation check (#33)" on
  Q9 (`fix spec+code` for this item): enforce an aggregate pushed-collection byte cap well below 64 MiB (with sensible
  string bounds) plus non-grandfathered template invariants on bundle import, and update `R-XQSR9` / `R-GTD84`.
- Completion criteria: Add a stored-template validator in `decode_templates` enforcing non-grandfathered invariants
  (`TEMPLATE_FIELDS_CAP`, placement exclusivity, `local_host_templates` exclusivity, `check_initial_prompt`,
  `check_permission_flags`, `check_wrapper_prefix`, `custom_agent` ID shape), add an aggregate decoded/pushed-collection
  size cap well below `UI_CHANNEL_MAX_MESSAGE` (64 MiB) plus reasonable bounds on unbounded host/wrapper strings so no
  imported bundle can exceed the UI snapshot limit, update `crates/farhelm-helm/src/store/CONTRACT.md` (`R-XQSR9`) and
  `CONTRACT/security.md` (`R-GTD84`), and add unit tests.
- Execution: planned in `plans/queue/config-bundle-snapshot-cap-invariants.md`

## trailing-agent-launch-env-card-omits-size-and-prepare.md

- Outcome: `fix spec+code`
- Assessment: Confirmed on `main` (`649b5362`) by source inspection. `ApprovalAction::LaunchEnvironment`
  (`crates/farhelm-proto/src/approvals.rs`, `crates/farhelm-helm/src/agent_requests.rs:4844-4905`,
  `crates/gui/farhelm-gui/src/approvals/model.rs:502-543`) omits the bound Tensorlake sandbox CPU/memory/disk size and
  conditional billed snapshot preparation that `Allow` authorizes as the user's sole confirmation (`R-VC2HW`), even
  though the helm already binds `CreationScope`.
- Decision: Maintainer chose "Show size & preparation on agent approval cards (#49); document current-recipe size for
  skip switches (#50, #51)" on Q10 (`fix spec+code` for this item): carry and display the bound machine size and
  conditional billed preparation on agent `LaunchEnvironment` approval cards and update `R-GHTWC`.
- Completion criteria: Carry the bound sandbox size and conditional billed preparation scope on
  `ApprovalAction::LaunchEnvironment` (bumping/splitting the card tag if needed per `R-YKJJ5` so older UIs cannot
  approve without showing it), render both clearly in `crates/gui/farhelm-gui/src/approvals/model.rs`, update
  `CONTRACT/agent-cli-environments.md` (`R-GHTWC`), add protocol/helm/GUI tests, and run the user-facing text review per
  `AGENTS.md`.
- Execution: planned in `plans/queue/agent-launch-env-card-size-prepare.md`
