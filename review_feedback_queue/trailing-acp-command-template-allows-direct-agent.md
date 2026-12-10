# Command templates can declare Antigravity (ACP) even though they cannot be applied

Reviewed commit: d3fe68d45d4a568c0d24bd777a032611ca23cfa4

## TLDR

Both the template validator and the GUI template editor allow saving a Command template that declares Antigravity (ACP),
even though direct agents cannot launch through a raw command template, producing a saved template that cannot be
applied.

## Details

Bucket: `other`. From the trailing review of
`0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`, Antigravity CLI `agy -p`, `gemini-4-neon` at high reasoning effort under
`persistent-review`). The reviewer record below is copied from the run's findings logs.

### check_template_shape and GUI Field::refusal allow saving unappliable Command templates declaring Antigravity (ACP)

Reviewer record `g11/c4` (finding); location: crates/farhelm-proto/src/launcher.rs:589-703 (commit d3fe68d45).

**Revision note**: Reclassified from Turn 1 `candidate` to `finding` after tracing all template save callers
(`crates/farhelm-helm/src/templates.rs:104`, `crates/farhelm-helm/src/agent_requests.rs:3504-3508`,
`crates/gui/farhelm-gui/src/templates/editor.rs:734`, and `crates/gui/farhelm-gui/src/templates/fields.rs:237-242`).
**Reviewed commit**: d3fe68d45d4a568c0d24bd777a032611ca23cfa4 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: Both the GUI Templates dialog (switching an Antigravity (ACP) Agent template to Command) and
`farhelm agent template create/edit` (`--command ... --agent antigravity-acp --yolo`) accept and save a Command template
declaring Antigravity (ACP), even though such a template can never be applied and violates `R-BKGDB` and `R-YHNGN`.
**Details**: Commit `d3fe68d45d4a568c0d24bd777a032611ca23cfa4` added `LaunchHarness::declarable_by_command()`
(`crates/farhelm-proto/src/launch.rs:213`, returning `false` for shells and `AntigravityAcp`) and enforced it in
`CommandLaunch::validate` (`crates/farhelm-proto/src/session_launch.rs:178-184`), `apply_template`
(`crates/farhelm-proto/src/launcher.rs:942-950`), and the GUI dropdown filter
(`crates/gui/farhelm-gui/src/templates/editor/rows.rs:303`). However, neither of the shared save-time checks in
`crates/farhelm-proto/src/launcher.rs` enforces it: (1) `check_template_shape`
(`crates/farhelm-proto/src/launcher.rs:589-703`), which already rejects impossible same-template combinations (such as
`custom_agent` without `Custom`, `declares_custom_agent()` with `yolo == Some(false)`, or free-text `effort` on a
built-in agent), does not reject `kind == Some(LauncherKind::Command)` (or `sets_command_fields()`) paired with
`agent.is_some_and(|a| !a.declarable_by_command())`; (2) `TemplateFields::sets_agent_only_fields`
(`crates/farhelm-proto/src/launcher.rs:484-499`) excludes `self.agent` on the premise that a command launch may declare
any agent type, which is false when `!agent.declarable_by_command()`. As a result, every save path lets an unappliable
Command template be saved: (a)
`farhelm agent template create foo --command "agy acp {farhelm_args}" --agent antigravity-acp --yolo` (and
`template edit <cmd-template> --agent antigravity-acp`) passes `mixes_launch_kinds` and `check_template_shape`
(`crates/farhelm-helm/src/agent_requests.rs:3504-3508`), presents an approval card, and writes a broken template; (b) in
the GUI Templates dialog, switching an Antigravity (ACP) Agent template to Command renders
`Antigravity (ACP) (not offered)` (`editor/rows.rs:320`), yet `Field::refusal`
(`crates/gui/farhelm-gui/src/templates/fields.rs:237-242`) checks only `LaunchHarness::is_shell` rather than
`!LaunchHarness::declarable_by_command()` and `check_template_shape` returns `Ok(())`, so Save succeeds and
`PUT /api/templates/{name}` (`crates/farhelm-helm/src/templates.rs:104`) persists it. Violates
`CONTRACT/templates.md:76` (`R-BKGDB`: "Incompatible template fields stay visible and prevent saving until corrected or
removed") and `CONTRACT/agent-cli-launch.md:22-24,181-188` (`R-YHNGN`). Fix: refuse
`(template.fields.kind == Some(LauncherKind::Command) || template.fields.sets_command_fields()) && template.fields.agent.is_some_and(|a| !a.declarable_by_command())`
in `check_template_shape` (matching the existing shell/direct-agent messages), consider treating
`!agent.declarable_by_command()` as agent-only in `sets_agent_only_fields`, and update
`crates/gui/farhelm-gui/src/templates/fields.rs:237-242` to refuse `!agent.declarable_by_command()` inline on
`Field::Agent`. Cross-group note: spans `g11` (`farhelm-proto/src/launcher.rs`), `g12` (`agent_requests.rs`), and `g23`
(`templates/fields.rs`). **possible_cover**: none **proposed_drop**: none

### Agent template create/edit and PUT /api/templates can save an unappliable Command template declaring antigravity-acp (and shells)

Reviewer record `g12/f4` (finding); location: crates/farhelm-helm/src/agent_requests.rs:3408-3540 (commit d3fe68d45);
crates/farhelm-helm/src/templates.rs:98-115.

**Reviewed commit**: d3fe68d45d4a568c0d24bd777a032611ca23cfa4 **Suggested bucket**: other **Confidence**: confirmed
**TLDR**: An agent running `farhelm agent template create <name> --command "..." --agent antigravity-acp --yolo` (or
editing an existing command template, or an HTTP `PUT /api/templates/{name}`) gets past helm validation, presents an
approval card to the user, and saves a Command template that can never be applied or launched (every application fails
with `apply_template` refusing the undeclarable agent type). **Details**:

1. In `crates/farhelm-helm/src/agent_requests.rs:3488-3508` (`write_template_for_agent`), `with_launch_kind` sets
   `kind = Some(LauncherKind::Command)` when `--command` is present, `mixes_launch_kinds`
   (`agent_requests.rs:3931-3936`) permits `agent` on Command templates (since `--agent` declares a command's agent
   type), and `farhelm_proto::launcher::check_template_shape` (`crates/farhelm-proto/src/launcher.rs:589-703`) — also
   the sole validator in `crates/farhelm-helm/src/templates.rs:104` (`store_template`) — never checks
   `agent.declarable_by_command()`.
2. Unlike a model-only modifier template whose harness is deferred until apply (R-5EZHH), a template that explicitly
   pairs `kind: Command` (or command-only fields) with `!agent.declarable_by_command()` (`AntigravityAcp`, `Bash`,
   `Zsh`) is unconditionally invalid under R-YHNGN and R-8TXJ4, yet `write_template_for_agent` still shows an approval
   card and persists it, only for `apply_template` to refuse it on every subsequent use.
3. Note: closely related to `g11 c4` (proto `check_template_shape`) and `g23 f1` (GUI template editor); `Bash` and `Zsh`
   share the same pre-existing save-time omission.
4. **How to verify**: Call `write_template_for_agent` (or `PUT /api/templates/bad`) with `kind: Command`,
   `command: "agy acp {farhelm_args}"`, `agent: AntigravityAcp`, `yolo: true`: `check_template_shape` returns `Ok(())`
   and the write succeeds, while `apply_template` refuses it.
5. **Fix**: Reject `fields.kind == Some(LauncherKind::Command) || fields.sets_command_fields()` paired with
   `fields.agent.is_some_and(|a| !a.declarable_by_command())` in `farhelm_proto::launcher::check_template_shape` (shared
   by `store_template` and `write_template_for_agent`). **possible_cover**: none (note: `templates.rs:5-10` and
   `R-MDN9D` describe shape-only save checks, while `R-YHNGN` states that a template declaring `antigravity-acp` on a
   command launch refuses it, pinned only on `apply_template`) **proposed_drop**: none

### Template editor allows saving a Command template declaring a non-declarable direct agent (Antigravity (ACP))

Reviewer record `g23/f1` (finding); location: crates/gui/farhelm-gui/src/templates/fields.rs:237 (commit d3fe68d45).

- **Reviewed commit**: d3fe68d45d4a568c0d24bd777a032611ca23cfa4
- **Suggested bucket**: other
- **Confidence**: confirmed
- **TLDR**: In the Templates editor, switching an Antigravity (ACP) template from Agent to Command shows the agent as
  "(not offered)" yet still lets the user save the template without error; applying that saved template later always
  fails.
- **Details**: Commit d3fe68d45 updated the template editor dropdown
  (`crates/gui/farhelm-gui/src/templates/editor/rows.rs:303`) to filter built-in agents on Command templates with
  `agent.declarable_by_command()` (excluding `LaunchHarness::AntigravityAcp`, per R-GFBK1 / R-YHNGN), and updated
  `apply_template` (`crates/farhelm-proto/src/launcher.rs:942`) to refuse
  `LauncherKind::Command if !agent.declarable_by_command()`. However, `Field::refusal` in
  `crates/gui/farhelm-gui/src/templates/fields.rs:237-242` was not updated: it only refuses `Field::Agent` on Command
  templates when `fields.agent.is_some_and(LaunchHarness::is_shell)`. Because `Field::Agent.offered(fields)` returns
  `fields.kind.is_some()` (`fields.rs:203`) and `check_template_shape` (`crates/farhelm-proto/src/launcher.rs:589-703`)
  does not reject `Command` + non-declarable agent either, switching an `Antigravity (ACP)` Agent template to `Command`
  via `Editor::choose_kind` (`crates/gui/farhelm-gui/src/templates/editor.rs:493-503`) keeps
  `fields.agent = Some(LaunchHarness::AntigravityAcp)`, displays `Antigravity (ACP) (not offered)` (`rows.rs:320`),
  reports no field refusal, and allows Save to succeed. Violates R-BKGDB ("Incompatible template fields stay visible and
  prevent saving until corrected or removed"), R-72V1B ("other incompatible choices stay visible and block save"), and
  R-GFBK1's stated intent.
  - **How to verify**: In `crates/gui/farhelm-gui/src/templates/fields_tests.rs`, build a `Draft` with
    `kind: Some(LauncherKind::Command)` and `agent: Some(LaunchHarness::AntigravityAcp)` and check `draft.refusal(None)`
    (currently returns `None`, allowing save); or in `editor_tests.rs`, open an Agent template with `Antigravity (ACP)`,
    switch to Command, and click Save.
  - **Fix**: In `crates/gui/farhelm-gui/src/templates/fields.rs:237-242`, mirror `apply_template`
    (`crates/farhelm-proto/src/launcher.rs:933-950`): keep the shell-specific message when `agent.is_shell()`, and add a
    check for `fields.agent.is_some_and(|agent| !agent.declarable_by_command())` when
    `fields.kind == Some(LauncherKind::Command)` returning
    `format!("{} runs only as an agent launch. Choose it on the Agent tab.", agent.display_name())` (matching
    `apply_template`), with unit/editor test coverage.
- **possible_cover**: none
- **proposed_drop**: none

### Provenance

Trailing code review of `0707b8918569d7e6cbfe7be26310413179fc1784..c077ca07355ee7dc386d6da49e49b9c09bb02aa8` (run
`ebd2ae9e-5860-45e6-ad25-7c84dc9f251c`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `g11/c4` (finding, verified), group `g11-acp-type-contracts-and-proto`, findings log line 9
- `g12/f4` (finding, duplicate), group `g12-acp-type-helm-and-supervisor`, findings log line 11
- `g23/f1` (finding, duplicate), group `g23-gui-launcher-sessions-settings`, findings log line 1
