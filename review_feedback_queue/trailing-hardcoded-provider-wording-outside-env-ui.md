# Shared GUI modules hardcode environment provider names outside environment_ui.rs

Reviewed commit: 6add9ae0fa3031f713300ec3e064f2615a818e5d

## TLDR

Multiple shared GUI modules (launcher, Settings, notices, session list, session pane, and host identity) now hardcode
provider-specific names ("sandbox or container", "Tensorlake, Podman, or both", "Container is stopped") outside
`environment_ui.rs`. Adding a new disposable-environment provider will silently leave those strings stale without a
compiler error, and the session row menu's "Stop and suspend" item prints "sandbox or container" even when the exact
provider is already known.

## Details

Bucket: `other`. From the trailing review of
`ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Shared launcher files hardcode 'container or sandbox' / 'containers and sandboxes' outside environment_ui.rs (violates R-C2J4H / R-48XTJ)

Reviewer record `copy-launcher-and-templates/l8` (finding, log line 22); location:
`crates/gui/farhelm-gui/src/launcher/destination_rows.rs:139`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

crates/farhelm-helm/src/environment/CONTRACT.md R-C2J4H ('Per-provider wording, marks and help in the UI live in one
exhaustive UI module'), INTERNALS.md R-48XTJ, and AGENTS.md ('Code rules') require all provider wording in the GUI to
live in crates/gui/farhelm-gui/src/environment_ui.rs (matching how environment_ui.rs:18-20 owns
skip_session_confirmations_help for multi-provider sentences). Commit 6add9ae0fa3031f713300ec3e064f2615a818e5d replaced
generic 'disposable environment' / 'new environment' / 'new sandbox' text with hardcoded provider names in four shared
launcher locations outside environment_ui.rs:

1. crates/gui/farhelm-gui/src/launcher/destination_rows.rs:139: "Run on an existing host, or create a new container or
   sandbox for each session."
2. crates/gui/farhelm-gui/src/launcher/destination_rows.rs:179: "Software and credentials for the new container or
   sandbox." (even though `let words = ProviderUi(target.provider());` is already in scope at line 178)
3. crates/gui/farhelm-gui/src/launcher/view/checkout.rs:87-88: `ENVIRONMENT_CHECKOUT_LIFETIME` hardcodes "inside the new
   container or sandbox."
4. crates/gui/farhelm-gui/src/launcher/view/search.rs:1052,1055: `environment_refusal` hardcodes "New containers and
   sandboxes always start in their home folder." and "You can't browse folders in a new container or sandbox before it
   starts." Verify by inspecting those four files against crates/gui/farhelm-gui/src/environment_ui.rs and R-C2J4H. Fix
   by moving these provider-naming strings into exhaustive helpers in crates/gui/farhelm-gui/src/environment_ui.rs (and
   using `ProviderUi(target.provider())` where the chosen provider is already known, as in destination_rows.rs:179 and
   checkout.rs).

### Shared Settings and notice files newly hardcode provider names outside environment_ui.rs (R-C2J4H, R-48XTJ)

Reviewer record `copy-settings-and-chrome/f7` (finding, log line 14); location:
`crates/gui/farhelm-gui/src/notices.rs:88`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

Per `crates/farhelm-helm/src/environment/CONTRACT.md` `R-C2J4H` ("Per-provider wording, marks and help in the UI live in
one exhaustive UI module"), `INTERNALS.md` `R-48XTJ`, and the exhaustive `ProviderKind` pattern established in
`crates/gui/farhelm-gui/src/environment_ui.rs:1009-1017` (`skip_session_confirmations_help`), UI sentences enumerating
all disposable-environment providers belong in `environment_ui.rs` behind an exhaustive `ProviderKind` match so the
compiler catches every site when a provider is added.

Commit `6add9ae0fa3031f713300ec3e064f2615a818e5d` newly replaced provider-agnostic wording with hardcoded provider
enumerations in four shared files in this group (plus rewrote a pre-existing enumeration in `transfer.rs`):

- `crates/gui/farhelm-gui/src/notices.rs:88` (`Notice::EnvironmentLaunchUnknown`): `"new environment"` ->
  `"new sandbox or container"`
- `crates/gui/farhelm-gui/src/settings/custom_agents.rs:34` (`COMMAND_HELP`): `"every host and environment."` ->
  `"every host, sandbox, and container."`
- `crates/gui/farhelm-gui/src/settings/recipes.rs:122-124` (`HELP`): `"The base determines which providers can run it."`
  -> `"Its base image determines whether it runs on Tensorlake, Podman, or both."` (alongside
  `"new sandbox or container sessions"`)
- `crates/gui/farhelm-gui/src/settings/recipes/editor.rs:958,1157,1231,1257`: `"this recipe's environments"` ->
  `"sandboxes and containers created from this recipe"`, plus hardcoded `"sandbox or container"` /
  `"sandboxes and containers"` in tunnel and save-effect help.
- (Pre-existing enumeration also kept outside `environment_ui.rs` at
  `crates/gui/farhelm-gui/src/settings/transfer.rs:651`: `"a container or sandbox deletion"`.)

Note: No hardcoded harness name like `"Antigravity (ACP)"` was added in production code in this group
(`settings/ntfy.rs` and `settings/tests.rs` hits are in unit tests only).

How to verify: Inspect the listed lines at `9236782a9d43bff28bef935e336314d2cd6887aa` against
`crates/farhelm-helm/src/environment/CONTRACT.md` `R-C2J4H`, `INTERNALS.md` `R-48XTJ`, and
`crates/gui/farhelm-gui/src/environment_ui.rs:1005-1017`.

Fix: Move provider-enumerating UI sentences into `crates/gui/farhelm-gui/src/environment_ui.rs` behind exhaustive
`ProviderKind` matches (matching `skip_session_confirmations_help`) or keep provider-agnostic wording in shared modules.

### Shared UI modules hardcode 'sandbox or container' instead of delegating to the exhaustive provider UI module

Reviewer record `copy-sessions-terminal-and-smoke/f6` (finding, log line 6); location:
`crates/gui/farhelm-gui/src/session_list/menu.rs:1479`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other (code-rule violation and minor UX inconsistency in `menu.rs`; no data loss or security impact,
  and the confirmation dialogs themselves still name the exact environment).
- Confidence: confirmed.
- `proposed_drop`: none
- `possible_cover`: none

Commit `6add9ae0fa3031f713300ec3e064f2615a818e5d` replaced provider-neutral "environment" wording with hardcoded
enumerations of the two current providers in three shared UI modules:

1. `crates/gui/farhelm-gui/src/session_list/menu.rs:1476-1491` (`Stop and suspend` item description): uses
   `"... suspend its sandbox or container"` across all four `StopTarget` arms, even though `environment.ui` is already
   in scope right above on line 1471 (`environment.ui.suspend_action(Some(stops))`), which names the exact provider
   (`sandbox` vs `container`) in the tooltip. Note also that the new description drops "whole", whereas the tooltip and
   `R-W3T7H` emphasize suspending the whole sandbox/container.
2. `crates/gui/farhelm-gui/src/session_list/bulk.rs:1335-1336` and `1347`: hardcodes `"sandboxes or containers"` and
   `"sandbox or container"` in bulk Delete confirmation tooltips.
3. `crates/gui/farhelm-gui/src/session_pane/details.rs:463-465`: hardcodes `"sandbox or container"` in `checkout_mark`.
   Under `crates/farhelm-helm/src/environment/CONTRACT.md` R-C2J4H ("Per-provider wording, marks and help in the UI live
   in one exhaustive UI module") and `INTERNALS.md` R-48XTJ, provider-specific wording belongs in the exhaustive
   provider UI module so adding a future provider forces a compile-time update instead of silently leaving stale
   provider lists in shared code.

- Verification: Read `menu.rs:1463-1495`, `bulk.rs:1330-1352`, `details.rs:460-470`, and `R-C2J4H` / `R-48XTJ`.
- Fix: In `menu.rs:1476-1491`, derive the `Stop and suspend` description from `environment.ui` (just like its tooltip on
  line 1471), naming the actual provider and preserving "whole". For `bulk.rs` and `details.rs`, either pass provider
  wording from the exhaustive provider UI module (or a shared collective noun defined in that module alongside the
  exhaustive provider enum).

### phase::evidence hardcodes provider-specific 'Container is stopped' wording outside environment_ui.rs (R-C2J4H / R-48XTJ)

Reviewer record `copy-hosts-approvals-and-goldens/f5` (finding, log line 10); location:
`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:635`.

- Reviewed commit: `6add9ae0fa3031f713300ec3e064f2615a818e5d` (verified present at pinned tip
  `9236782a9d43bff28bef935e336314d2cd6887aa`)
- Suggested bucket: other (contract/architecture rule R-C2J4H / R-48XTJ violation for future provider extensibility; no
  current runtime mislabeling because only Podman emits `EnvironmentStatus::Stopped` today).
- Confidence: confirmed
- `proposed_drop`: none
- `possible_cover`: none

In `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:631-642`, commit `6add9ae0fa3031f713300ec3e064f2615a818e5d`
changed `HostStateView::Stopped` in `phase::evidence()` from:

- `waiting_for_place == true`: `"The environment is stopped; waiting for its container host to reconnect."`
- `waiting_for_place == false`: `"The environment is stopped. Resume starts it again; its files remain."` to:
- `waiting_for_place == true`: `"Container is stopped. Waiting for its container host to reconnect."`
- `waiting_for_place == false`: `"Container is stopped. Resume to start it again — your files are kept."`

Although today only Podman produces `EnvironmentStatus::Stopped` (`crates/farhelm-helm/src/environment/podman.rs:1616`;
Tensorlake in `crates/farhelm-helm/src/tensorlake/hosts.rs:91-115` never emits `Stopped`), `EnvironmentStatus::Stopped`
and `HostState::Stopped` / `HostStateView::Stopped` are generic provider-agnostic states handled generically by
`crates/farhelm-helm/src/manager.rs:4280`. Both `phase::host_evidence()`
(`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:436-463`) and `session_pane/unavailable.rs:251-253,338-355`
delegate provider-specific wording for `TensorlakeChanging`, `Suspended`, and `Deleting` to `ProviderUi` in
`crates/gui/farhelm-gui/src/environment_ui.rs`, yet fall through to `phase::evidence()` for `HostStateView::Stopped`.

Hardcoding `"Container is stopped..."` directly inside `phase.rs` (outside `environment_ui.rs`) violates
`crates/farhelm-helm/src/environment/CONTRACT.md` R-C2J4H ("Per-provider wording, marks and help in the UI live in one
exhaustive UI module. Provider UI differences stay exhaustive decisions in that one module") and `INTERNALS.md` R-48XTJ
(`AGENTS.md`, "Code rules").

How to verify: Inspect `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:436-463,631-642`,
`crates/gui/farhelm-gui/src/session_pane/unavailable.rs:251-253,338-355`,
`crates/farhelm-helm/src/environment/podman.rs:1616`, and `crates/farhelm-helm/src/tensorlake/hosts.rs:91-115`.
Conclusion is supported directly by source and contract analysis.

Fix: Move the provider-specific stopped wording into an exhaustive
`ProviderUi::stopped_detail(self, waiting_for_place: bool)` method in `crates/gui/farhelm-gui/src/environment_ui.rs`,
dispatch `HostStateView::Stopped` through `ProviderUi` in `phase::host_evidence()` and
`unavailable::environment_notice()`, and keep the providerless fallback in `phase::evidence()` provider-neutral (e.g.,
"This environment is stopped...").

### Provenance

Trailing code review of `ff174b181d8687e1419254ed7cbb20aa3cbde200..9236782a9d43bff28bef935e336314d2cd6887aa` (run
`d6fcea25-f091-4dd0-8001-ae8a724576c1`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `copy-launcher-and-templates/l8` (finding), group `copy-launcher-and-templates`, findings log line 22
- `copy-settings-and-chrome/f7` (finding), group `copy-settings-and-chrome`, findings log line 14
- `copy-sessions-terminal-and-smoke/f6` (finding), group `copy-sessions-terminal-and-smoke`, findings log line 6
- `copy-hosts-approvals-and-goldens/f5` (finding), group `copy-hosts-approvals-and-goldens`, findings log line 10
