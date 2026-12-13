# LaunchHarness::require_offered leaks CLI flag --agent grok-build into desktop GUI errors and tooltips

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a

## TLDR

Desktop app error messages and hover tooltips for old Grok sessions and templates tell users to pass
`--agent grok-build`, a command-line flag that does not exist in the GUI.

## Details

Bucket: `other`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### LaunchHarness::require_offered leaks CLI flag `--agent grok-build` into desktop GUI errors and tooltips

Reviewer record `grok-core/f2` (finding, log line 9); location: `crates/farhelm-proto/src/launch.rs:193-204`.

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a Suggested bucket: other Confidence: confirmed Proposed drop:
none Possible cover: none (corresponds to grok-gui/f3 on the GUI side) TLDR: Desktop app error messages and tooltips for
old Grok templates and sessions tell users to pass `--agent grok-build`, a command-line flag that does not exist in the
GUI. Details: In `crates/farhelm-proto/src/launch.rs:193-204`, `LaunchHarness::require_offered` returns
`"Grok (old) is no longer offered. Change or remove the agent type. For Grok Build 2.x use --agent grok-build."`
unconditionally for `LaunchCompatibility::OldGrok`. While the CLI contract (`CONTRACT/agent-cli-launch.md` R-BA5NJ) asks
for `--agent grok-build` on CLI refusals, `require_offered` is directly surfaced verbatim across all 7 desktop GUI paths
where no CLI flags exist (confirmed with `grok-gui`):

- `crates/gui/farhelm-gui/src/launcher/request.rs:287` (Launcher primary action refusal when cloning or replacing an old
  Grok session before changing the agent)
- `crates/gui/farhelm-gui/src/templates/dialog.rs:861` (quick-launch bolt and shortcut key hover tooltips for old Grok
  templates)
- `crates/gui/farhelm-gui/src/templates/fields.rs:241` (Templates editor Agent field refusal)
- `crates/gui/farhelm-gui/src/templates/editor/rows.rs:419` (Templates editor Agent dropdown unavailable option
  explanation)
- `crates/gui/farhelm-gui/src/templates/editor.rs:740` (Templates editor validation refusal)
- `crates/gui/farhelm-gui/src/templates/save_panel.rs:148` (Templates save panel refusal)
- `crates/gui/farhelm-gui/src/templates/apply.rs:321` (Templates apply refusal)
- plus `crates/farhelm-proto/src/launcher.rs:600-602` & `918` (`check_template_shape` and `apply_template` refusals,
  which also reach the GUI). Verification: Inspect the string returned by `LaunchHarness::Grok.require_offered()` and
  its callers in `crates/gui/farhelm-gui/src/templates/` and `crates/gui/farhelm-gui/src/launcher/request.rs`. Fix: Keep
  the shared GUI/proto refusal wording UI-neutral (e.g.,
  `"Grok (old) is no longer offered. Change or remove the agent type; choose Grok Build 2.x instead."`), and append or
  supply the `--agent grok-build` CLI flag hint only on CLI / agent-request surfaces (or provide separate UI vs CLI
  helper methods).

### Desktop GUI surfaces tell users to pass CLI flag '--agent grok-build' when repairing old Grok sessions and templates

Reviewer record `grok-gui/f3` (finding, log line 9); location: `crates/gui/farhelm-gui/src/templates/fields.rs:241`.

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a Suggested bucket: other Confidence: confirmed Proposed drop:
none Possible cover: duplicates grok-core/f2 (same root cause in `LaunchHarness::require_offered`) TLDR: When a desktop
user opens an old Grok template in Templates, hovers its shortcut buttons or agent dropdown, applies or quick-launches
it from the launcher or switcher, saves a template from an old Grok Clone, or tries to launch an unedited Clone/Replace
with of an old Grok session, the error and tooltip text tells them to use the CLI flag `--agent grok-build` instead of
picking Grok Build 2.x in the GUI. Details: Turn 2 synthesis refinement enumerating every GUI surface that renders
`LaunchHarness::Grok.require_offered()` (`crates/farhelm-proto/src/launch.rs:193-203`, which appends
` For Grok Build 2.x use --agent grok-build.` unconditionally):

1. `crates/gui/farhelm-gui/src/launcher/request.rs:287` — submitting Clone or Replace with on an old Grok session (Agent
   or Command tab) without switching agents.
2. `crates/gui/farhelm-gui/src/templates/editor.rs:740` (via `farhelm_proto::launcher::check_template_shape` at
   `crates/farhelm-proto/src/launcher.rs:601`, hit before `fields.rs:241`) and
   `crates/gui/farhelm-gui/src/templates/fields.rs:241` — saving an unedited old Grok template in the Templates editor.
3. `crates/gui/farhelm-gui/src/templates/save_panel.rs:148` (via `check_template_shape`, hit before `fields.rs:241`) —
   saving a template via 'Save as template' from a Clone of an old Grok session with Agent type checked.
4. `crates/gui/farhelm-gui/src/templates/dialog.rs:861` — Templates dialog quick-launch bolt and number-key shortcut
   tooltips on an old Grok template.
5. `crates/gui/farhelm-gui/src/templates/editor/rows.rs:419` — Templates editor agent dropdown unavailable-option
   tooltip (`Grok (old) (not offered)`).
6. `crates/gui/farhelm-gui/src/templates/apply.rs:321` (via `farhelm_proto::launcher::apply_template` at
   `crates/farhelm-proto/src/launcher.rs:918`) — applying or quick-launching an old Grok template via launcher `tl:`
   search (`dispatch::search_row_batch`), quick switcher `tl:` pick (`dispatch::pick_from_switcher`), `Cmd+J` template
   list pick (`dispatch::launch_from_list`), or quick-launch bolt/number-key/sequence (`dispatch::dispatch`). Full-crate
   search confirmed no other GUI surfaces call `require_offered()`, `require_start_supported()`, or emit
   `--agent grok-build`. None of the GUI tests added in commit `65877eaec9` assert against the CLI flag leaking into GUI
   copy (they check only `contains("Grok")` / `contains("Change or remove the agent type")`). Fix: split CLI vs GUI
   wording (e.g., omit `--agent grok-build` from `require_offered` or parameterize it with a wording mode like
   `ReadinessWording`) so GUI refusals and tooltips advise choosing `Grok Build 2.x` while CLI/helm surfaces keep
   `--agent grok-build`.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `grok-core/f2` (finding), group `grok-core`, findings log line 9
- `grok-gui/f3` (finding), group `grok-gui`, findings log line 9
