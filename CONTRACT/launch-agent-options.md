+++
kind = "area"
scope = "Agent-launch choices: permission vocabulary (Guarded/Custom/YOLO...), Guarded defaults, wrapper prefix, model catalog and family words, danger banner, permission and prefix memory, YOLO classification and host confirmation, workspace-trust policy and hints"
+++

# Agent launch options

The choices an agent launch carries besides its folder and host: model, effort, permission mode and wrapper prefix; what
each permission word means and which launches count as YOLO; the host's YOLO confirmation; what Farhelm remembers
between launches; and workspace trust with its hints. The launcher's layout and keys are in the launcher-composer and
launcher-flow parts, the `farhelm` command line's launch flags in agent-cli-launch, the agent YOLO rule and approval
cards in agent-cli-approvals, and each harness's own models, efforts and permission flags in its harness part.

## Summary

**What an agent launch carries**

- R-GGZXH: Agent launches for the twelve built-in agent types (list in detail, three experimental) carry the agent type
  plus supported model, effort and permission choices and an optional wrapper prefix.
- R-65SFS: Model is optional for every harness and omitted models and efforts leave their flags out. OpenCode and Grok
  offer no effort choice, and Grok accepts no model choice.
- R-EGCND: A requested effort may be clamped or rejected by the provider's capabilities (known gap; stated for Goose, Pi
  and OMP, scope in detail).
- R-KRCHY: An invalid harness/model/effort/permission combination cannot launch.

**The wrapper prefix**

- R-ERPMS: The wrapper prefix is a shell-style word list placed before both start and resume commands (also before
  Goose's `env` words, and before Codex's home probe, R-T7RS3, during which it must not ask for input in the terminal),
  each word kept exactly as typed.
- R-A2100: At execution the prefix words are joined with spaces, followed by Farhelm's launch arguments as single-quoted
  words, and run by non-login, non-interactive `bash -c`.
- R-2EJVX: The wrapper editor refuses empty prefixes, NUL, Farhelm placeholder words, and prefixes exceeding 16 KiB
  total UTF-8 bytes or 256 words; placeholders are never substituted in a wrapper.
- R-EK891: Templates, remembered prefixes, approvals and fingerprints keep the raw wrapper words; editors show them
  joined with spaces.
- R-85Y2P: Farhelm does not inspect what a wrapper does; the user asserts it runs the selected program with Farhelm's
  arguments and environment passed through (accepted).
- R-7KVGS: A wrapper prefix is not tied to an agent type; whoever composes the launch chooses both and is responsible
  for matching them.
- R-6H6E6: A named template's prefix stays user-configured if a later CLI flag changes the agent type; that needs no
  separate wrapper approval.

**Permission words and their meaning**

- R-BCYZQ: The visible launch permission vocabulary is Guarded, Custom, Approve, Smart approve, Chat and YOLO.
- R-QJB3P: Guarded requests a check that can refuse or escalate (classifier, AI reviewer, sandbox or asking). YOLO
  requests bypassing those checks. Distinguish launch intent, native settings and observed risk (detail). For direct
  agents require current positive evidence for green.
- R-53A55: Guarded is the default permission for every agent type that supports it when none is chosen; this does not
  change when defaults apply or override a remembered choice.
- R-ANTM3: Guarded uses flags or a protocol mode. Terminal Codex also gets settings in a per-session profile (exceptions
  in detail). Codex (Farhelm) uses automatic review over its protocol. Every supported resume keeps Guarded. For Claude
  (Farhelm), verify model support and SDK acceptance of auto before the first prompt on launch, resume and clear
  (R-3CZP5).
- R-BFYED: Pi, OpenCode and Goose default to YOLO.
- R-QTED7: Custom (for Claude, Antigravity (TUI), Codex, Grok, Muse and OMP) takes user permission flags, split into
  literal previewed words with no expansion. Empty lists and incomplete quotes are refused, and so are harness-reserved
  option words before a bare `--` (`--leader`/`--no-leader` on Grok, `-p`/`--profile` in any spelling, `--no-daemon` and
  `--dangerously-bypass-hook-trust` on Codex, `--settings` on Claude, `--append-system-prompt` on OMP and Grok,
  `--rules` and `--cwd` on Grok), with a clear message.
- R-RRFDG: Farhelm neither checks Custom flags' effect nor infers a safety mode; every Custom session counts as YOLO,
  and the user keeps the flags limited to permissions.
- R-P2C21: Custom words persist in templates and recent setups, are editable in Clone/Replace with/Restart with (except
  retired agents, whose saved Custom words show read-only in the saved-launch summary until switched to an offered
  agent), reused by plain Restart/Replace, and cleared on an agent-type change in a launcher draft (the Templates editor
  keeps them visible for review; details in detail).

**Models**

- R-N4N6K: The helm owns the released model catalog and validates every agent-launch choice; the GUI never turns a model
  identifier into an argv fragment.
- R-79PS0: The catalog keeps older and current IDs with one latest model per family and agent type; a replaced model
  keeps its ID and efforts, and a model leaves the catalog only by deliberate removal once it is clearly obsolete.
- R-58YZZ: Typing a model never changes a selected harness: the typed id is read as that harness spells it (for
  OpenCode, a bare Zen name means `opencode/<model>`).
- R-98DHP: Picking another harness's model from the full list switches harness; with no harness chosen, a typed known
  model fills in its owner; custom or shared IDs need an explicit harness (a borrowed catalog is not shared, detail).
- R-PZTP9: Typing a family's versionless name exactly (ignoring ASCII case and any whitespace around it) in the model
  field highlights its latest model for the harness; Enter picks the full ID (owner rules in detail).
- R-0WA5C: A family word or current model ID offered only by other agents gets a fixed refusal, naming the agent only
  when a single agent offers it, except that the launcher's model field refuses another provider's ID under OpenCode as
  R-DZD9X says (wording in detail).
- R-XB084: An older model ID can still be used as a custom model on an explicitly chosen harness that has no entry for
  it.
- R-SBTHP: The launcher and template editor list current models first and earlier family members under Older models;
  launcher search uses the same heading and still offers past-launch matches.

**Switching agents and the danger banner**

- R-8RFZD: Switching agents in a launcher draft clears incompatible choices and a permission equal to the previous
  agent's default; the Templates editor keeps explicit saved fields visible until changed or removed, and
  `agent template edit` keeps fields it was not told to change or clear and refuses the edit if they no longer fit.
- R-2456G: When an agent switch or a template's reset to an agent's default makes the shown permission or an earlier
  permission in a direct sequence under R-5RZZ4 more dangerous, a red banner names both modes and why they changed, with
  Undo and dismiss (pause Undo during either Restart setup save, timing and motion in detail). For that sequence, reveal
  the composed New form with the warning before submission and require a fresh Launch after it appears. Undo restores
  the whole pre-sequence draft.
- R-5RZZ4: Danger order is chat/approve, then smart approve/Guarded, then YOLO/custom. Only a move to a later group
  triggers the banner, never a direct permission choice. A named template mode suppresses the warning only if named on
  or after the last agent switch with no subsequent default reset. A reset can trigger it even without a switch
  (first-agent and visible batch rules in detail). For a sequence outside the launcher ending on an agent, compare the
  final automatic mode with every earlier effective agent permission after each successfully applied template, including
  a selected agent's default. Skip shells and the unchosen starting default. Warn once, naming the most recent earlier
  mode in a safer group.

**What is remembered**

- R-RMC2Y: The permission mode of the last successful agent launch is remembered helm-wide across clients, except a
  harness default, a forced YOLO or a Custom launch clears the memory instead. Direct template launches ignore it
  (R-JAC03).
- R-XTM9M: The last wrapper prefix of a successful user agent launch is remembered helm-wide per agent type and per
  custom agent. A launch without one clears only that agent's memory. Direct template launches ignore prefix memory
  (R-JAC03).
- R-9ADRH: Deleting a custom agent forgets its remembered prefix (re-registering the same ID starts with none); a launch
  finishing after its agent was deleted remembers nothing.
- R-KQFHG: A fresh direct template launch starts with no prefix. Choosing agents while applying its templates keeps the
  prefix set so far unless a template sets or clears it. In an open launcher switching agent types or custom agents
  loads the new agent's remembered prefix over the old one, typed or not. Reselecting the same agent keeps the prefix.
- R-TN5FC: Agent-origin launches, command launches and Replace answers that copy a listed session (plain Replace,
  Replace as guarded instead) do not change the remembered prefix.
- R-QGM1Z: Reset choices returns permissions and the wrapper prefix to their remembered values; a recent setup's saved
  choices override them when used, but its historical trust value is ignored.

**Which launches are YOLO**

- R-6PJ1J: An agent launch is YOLO when its saved permission is YOLO, Custom, missing, or unsupported by its agent
  (incl. cached/older records).
- R-5F6PH: A plain shell has no permission mode, so its create, clone and replace never ask for YOLO consent.
- R-JKY2M: Guarded launches need a host that understands protocol 48 or later.

**The host's YOLO confirmation**

- R-NDFEJ: A YOLO launch on a host that asks before YOLO launches needs explicit confirmation.
- R-YA7TT: On a host that asks before YOLO launches, the helm refuses every YOLO create, clone, replace, replace with
  and restart with that lacks the override, before it sends a launch or restart request to the supervisor. Live changes
  require separate consent to one exact offer.
- R-B42JS: On a host that asks before YOLO launches, an agent may not start a command launch or a YOLO launch at all.
- R-XJ5AA: The `farhelm` command line has no YOLO override; a request from inside a session is an agent's and follows
  the agent rule.
- R-1QBY8: The GUI answers a YOLO refusal with a prominent confirmation at the starting control, naming the host and
  explaining the classification. Scroll the question into view when it takes focus (R-V6G9Y) and keep the focused answer
  in view when the question moves. A plain Replace's question can move between the session's row and the open session
  (cases in detail).
- R-V6G9Y: The YOLO question is inline with no Close; answers read Cancel, guarded, permanent, one-time; Cancel has
  initial focus (exception in detail).
- R-M95NG: On an identity-less host a YOLO answer applies only to the refusing connection; on a verified installation,
  both the one-time answer and Stop asking can survive a wake or a seen reconnect to that same installation.
- R-W3WBW: "Stop asking" first sets the host to start YOLO sessions without asking, then retries; if the setting fails,
  nothing starts.
- R-Y0FQK: If the launch changes before a YOLO answer can start it, nothing starts and the launcher, or for plain
  Replace the session, says why. For a connected checkout, Stop asking waits for a current preview and checks the
  original folder before saving and again before launching. The launcher saves nothing if the launch has already changed
  and reports a setting already saved. All three approving answers keep the original checkout folder unless the answer
  itself starts a wake that offered allocation after wake. A folder change requires review before another launch
  (disclosure lifetime and unlisted source in detail).
- R-F8ZQN: An explicit YOLO choice on an agent with a guarded mode also offers launching guarded instead; Restart with
  offers it only when the resulting draft still differs from the stored launch.
- R-W7PNN: A plain Replace of a saved YOLO agent launch, except one with Custom flags, offers Replace as guarded instead
  when the agent supports Guarded (compile details in detail).
- R-T8V44: A plain restart relaunches the stored launch and needs no YOLO confirmation again.
- R-JW1F1: Usual Replace answers, agent replace without launch flags or a template, agent clone and inherited spawn copy
  the stored command; old launches without permission flags keep it and get the YOLO gate.
- R-MHZA5: Clone, Replace with and Restart with compile new choices; for a missing/unsupported mode Clone and Replace
  with prefill the default (Guarded if offered).

**Workspace trust**

- R-3WWNF: Codex, Muse, Pi and Grok Build workspace trust comes from the destination policy and off-by-default Settings
  switches; there is no per-launch trust choice, and the old remembered trust value is ignored. Both Codex agents share
  the switch. With it off, Codex (Farhelm) can still save project trust (R-ZED3J). Grok saves the folders it is launched
  to trust (R-NGR7Y). Of the two Claude agents, only terminal Claude edits trust settings. Claude (Farhelm) needs the
  switch on every start and makes no trust edit (R-83Q6H).
- R-ZTZX0: New, Clone, Restart with, Replace with and agent-requested launches use the destination's workspace trust
  policy.
- R-VP1QF: An inherited spawn uses the same destination trust policy as Clone.
- R-WCNA4: Structured launches in a session's own sandbox or container trust the workspace automatically where Claude
  Code, either Codex agent, Muse, Pi, Antigravity (TUI) or Grok Build support it.
- R-DAWVX: Local hosts, SSH hosts and persistent hosts created with Add host follow Settings for workspace trust.
- R-6CA7Y: For launches with Custom permission flags, Farhelm best-effort detects trust overrides and then skips its own
  per-launch trust override (Antigravity (TUI)'s CLI flag, the per-session profile for Codex; known gap in detail).
- R-JRBR8: Plain Restart and the app's Replace answers that reuse the saved command keep the stored trust choice;
  Replace as guarded instead uses Replace with's policy. Claude (Farhelm) also requires current folder trust and
  enablement before starting.
- R-ZASES: Each agent's Settings folder-trust help states that the switch applies to agent launches (not Command
  launches) on local hosts, SSH hosts and persistent Add-host sandboxes—covering New, Clone, Restart with, Replace with,
  Replace as guarded instead and agent-requested launches, with a warning that auto-approved agents can choose any
  folder—while a session's own sandbox or container trusts its folder automatically and plain Restart or the app's
  reused-command Replace keeps its saved trust choice. In visible help and the switch's accessible description, scope
  these exceptions to terminal Claude Code. Claude (Farhelm) requires current trust on every start and runs only on
  local and ordinary SSH hosts.
- R-Q301Y: An accepted fresh-checkout retry keeps its original trust choice; an ordinary keyed retry whose resolved
  launch changes may refuse the reused key (accepted gap in detail). A retry that can start Claude (Farhelm) still
  requires both current switches.
- R-84Y3C: Without an override, Codex, Muse, Grok and Claude may still ask for directory trust. Farhelm sends no answers
  to their terminal prompts.
- R-7X2TV: A failed corrective read leaves trust settings unavailable; unknown trust is never treated as off.

**Workspace trust hints**

- R-ND4KD: Farhelm offers Claude's trust hint for a structured Claude launch.
- R-AB9VF: For structured agent launches, terminal Codex, Muse, Antigravity (TUI) and Grok Build show the nonmodal
  discovery hint while their recognized trust question is current, their switch is off and their hint is not dismissed.
- R-HBHEW: All workspace trust hints apply only on hosts where trust follows Settings.
- R-45MFK: While Claude's trust question is visible, the setting is off and the hint is not dismissed, an informational
  band appears above the terminal, below its tabs.
- R-1SNM2: The trust band takes layout space instead of covering the question, is announced without taking focus, and
  explains automatic answering needs editing Claude's settings.
- R-FX96Y: Band actions: Settings and caveats opens the trust switch; Don't show again stores a shared, reversible
  dismissal; × hides only the current occurrence.
- R-RR75A: The hint names the agent and offers Settings at its switch, Don't show again, and an occurrence-only ×.
- R-YP0AY: Each agent's hint dismissal is shared, independent of the others, and reversible beside its switch.
- R-436ME: A trust-setting or dismissal change made elsewhere updates the band live; Settings reads the current shared
  values when opened.
- R-FPC4P: A failed settings read never counts as an off switch.
- R-0G3BT: A failed Don't show again restores the band with an adjacent error while the session is shown (error-handling
  details in detail).
- R-CJ2QS: A trust hint's Don't show again save that fails after its session left the screen is logged, not surfaced.
- R-T9ZDC: Older stored session snapshots default the new hint evidence to absent; the legacy Claude hint stays
  Claude-only.

## Rules

### R-GGZXH: What an agent launch carries

The built-in agent types are Codex, Claude, Antigravity (TUI), Muse, Grok Build 2.x, Goose, Pi, OpenCode, OMP and the
three experimental direct integrations, Codex (Farhelm), Claude (Farhelm) and Antigravity (Farhelm) (R-X7A0R). Model,
effort and permission are carried where that agent type supports them.

enforced_by: test:crates/farhelm-proto/src/launch.rs::each_harness_offers_exactly_its_permissions, review

### R-65SFS: Omitted and unavailable choices

Grok's own rule is R-DGSFQ.

enforced_by: test:crates/farhelm-helm/src/launches.rs::opencode_refuses_an_unsupported_effort,
test:crates/farhelm-proto/src/launcher.rs::free_text_effort_needs_a_compatible_agent, review

### R-EGCND: Providers may clamp effort

Farhelm passes the requested effort (thinking level) but does not promise the provider honors it. The statement sits
with Goose's, Pi's and OMP's thinking levels; whether it covers the other harnesses is not stated.

enforced_by: review

### R-KRCHY: Invalid combinations cannot launch

enforced_by:
test:crates/farhelm-helm/src/launches.rs::custom_permissions_refuse_unsupported_modes_and_placeholder_words,
test:crates/farhelm-helm/src/launches.rs::opencode_refuses_an_unsupported_effort, review

### R-ERPMS: The prefix is a word list

Each word keeps its quotes and escapes exactly as typed. A Codex launch that carries a per-session profile also runs the
prefix once before the session, in front of the launch's own Codex program with `app-server --listen stdio://`, to ask
Codex for its configuration home (R-T7RS3). A wrapper therefore runs twice for such a launch. Such a launch fails, with
an error saying so, when the wrapper does not pass that subcommand through or Codex behind it does not answer.

During that first run the wrapper must not ask for input in the terminal, such as a password: the probe is not given the
terminal, so nobody can answer there and the launch fails. Someone whose wrapper has to ask uses a command launch
declared as Codex instead, which is not asked first. That launch carries no effort, workspace trust or Guarded settings
from Farhelm (R-T7RS3), so the command has to set them itself.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::codex_profiles_carry_a_home_probe_of_the_launchs_own_program,
test:crates/farhelm-proto/src/launch.rs::wrapper_prefix_preserves_raw_spelling_and_join_roundtrips,
test:crates/farhelm-helm/src/launches.rs::wrapper_prefix_surrounds_every_agent_start_and_resume

### R-A2100: How the prefix runs

The words are interpreted by non-login, non-interactive `bash -c` on the host or inside the container, which gives the
prefix full Bash expansion and operator meaning. Stored wrappers use the same interpretation without migration.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::wrapper_shell_line_interprets_only_the_raw_prefix,
test:crates/farhelm-supervisor/src/scope.rs::a_dollar_sign_in_an_argument_survives_the_wrapper

### R-2EJVX: What the wrapper editor refuses

enforced_by:
test:crates/farhelm-proto/src/launch.rs::wrapper_prefix_refuses_invalid_shape_nul_and_dequoted_placeholders,
test:crates/farhelm-proto/src/launch.rs::wrapper_prefix_limits_apply_to_new_values_but_not_to_the_shape_check

### R-EK891: Raw words are kept

enforced_by: test:crates/farhelm-proto/src/launch.rs::wrapper_prefix_preserves_raw_spelling_and_join_roundtrips, review

### R-85Y2P: The wrapper's behavior is the user's assertion

enforced_by: review

### R-7KVGS: Prefix and agent type are chosen together

This holds whether the launch is composed directly or through an agent.

enforced_by: review

### R-6H6E6: A template's prefix stays user-configured

enforced_by: review

### R-BCYZQ: The permission words

The visible launch permission vocabulary is `Guarded`, `Custom`, `Approve`, `Smart approve`, `Chat` and `YOLO`.

enforced_by: test:crates/farhelm-proto/src/launch.rs::all_permissions_lists_every_variant_once,
test:crates/farhelm-proto/src/launch.rs::permission_wire_words_match_serde

### R-QJB3P: Guarded and YOLO

**Design intent.** A user who wants the agent to handle routine work without asking about every command shouldn't have
to remember each harness's flags. Guarded asks for that harness's way of doing so while retaining a check that can
refuse or escalate. One harness may use a sandbox, another an automatic reviewer. YOLO asks to bypass those checks where
possible. Other limits, including host policy, can still apply.

Keep three questions separate when adding a harness or a permission control.

- What did the user ask Farhelm to launch? Guarded and YOLO are shortcuts. The harness integration translates the choice
  into flags or protocol settings. Keep that choice for operations that depend on launch intent.
- What is the agent using now? A switch inside the conversation changes the harness's own mode or combination of
  settings. A launch shortcut is neither a second switch nor evidence that a requested change took effect. Account for
  any startup option that still overrides the reported mode.
- What risk can Farhelm rule out? The shield communicates risk. The design goal is to show Guarded only when the
  evidence establishes it. Otherwise use the same warning as for YOLO. Say when access is unknown. That uncertainty
  doesn't mean the user chose YOLO or the agent reported it.

For a direct session show green only with current evidence of a recognized check and no launch bypass, pending
elevation, unresolved risk or run-long warning (R-X3YRS, R-P951M). A restored or stale listing alone cannot establish
this. A shield grants no authority. Keep terminal rules unchanged (R-SGT28).

enforced_by:
test:crates/farhelm-proto/src/direct_agent/tests.rs::a_restriction_alone_does_not_establish_guarded_permissions, review

### R-53A55: Guarded is the default

enforced_by: test:crates/farhelm-proto/src/launch.rs::every_harness_offering_guarded_defaults_to_guarded,
test:crates/farhelm-helm/src/launches.rs::request_defaults_compile_to_guarded_flags

### R-ANTM3: Guarded flags per harness

Terminal Claude uses `--permission-mode auto`, Grok uses the unified CLI's Guarded flags (R-1HHAJ), terminal Codex
`--approve-for-me` plus Guarded's settings in its per-session profile (below), Muse `--permission-profile :auto-review`,
Antigravity (TUI) `--mode auto`, and OMP `--approval-mode write`. Antigravity (Farhelm)'s Guarded is a protocol mode the
supervisor sets once the agent starts, with no flag (R-X38P6). Claude (Farhelm) requires both model support for auto and
the SDK's acceptance of auto before the first prompt, including after resume or clear (R-3CZP5).

Guarded Codex (Farhelm) requests workspace write, on-request approvals and automatic review (`auto_review`) on the
stable protocol (`experimentalApi: false`). The permission help explains who reviews requests outside the sandbox and
why human review is unavailable. Farhelm cannot verify that Codex shows the full grant (R-072SE, R-ADNGT).

Terminal Codex's `--approve-for-me` applies only to the conversation the launch opens or resumes. A Guarded terminal
Codex launch's per-session profile (R-T7RS3) therefore also carries on-request approvals, the workspace-write sandbox
and Codex's automatic reviewer, so a later conversation in the same Codex process (`/new`, `/clear`) stays Guarded too,
except where a trusted project's own `<project>/.codex/config.toml` overrides the profile or Codex reads a home the
profile did not go to (both in R-T7RS3). A launch saved before `--approve-for-me` keeps its old Guarded flags, which
hold for the whole process: `-a on-request -s workspace-write`, which the newest of them follow with
`-c approvals_reviewer="auto_review"`, the same settings as the profile. Where the reviewer flag is missing, the profile
gives the launch Codex's automatic reviewer from its next Restart or Replace, so the reviewer approves eligible actions
Codex would otherwise ask the user about (the maintainer's call, `spec-lore/HISTORY.md`).

enforced_by: test:crates/farhelm-helm/src/launches.rs::request_defaults_compile_to_guarded_flags,
test:crates/gui/farhelm-gui/src/permission/words.rs::codex_direct_explains_automatic_review,
test:crates/farhelm-supervisor/src/direct_agent/codex/policy.rs::guarded_checks_the_entire_sandbox_at_open_and_on_updates,
test:crates/farhelm-helm/src/launches.rs::guarded_modes_pin_fresh_and_resume_argv,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_guarded_profile_carries_exactly_its_three_settings,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::only_a_guarded_codex_selection_carries_guarded_settings,
test:crates/farhelm/tests/e2e/structured_launches.rs::a_guarded_codex_launch_carries_approve_for_me_and_its_settings_in_the_profile

### R-BFYED: The harnesses that default to YOLO

When no permission is chosen. Pi has only the YOLO mode (R-4BWJH).

enforced_by: test:crates/farhelm-helm/src/launches.rs::goose_maps_every_permission_without_unsolicited_overrides,
test:crates/farhelm-helm/src/launches.rs::pi_accepts_only_its_yolo_label_without_an_approve_flag, review

### R-QTED7: Custom permission flags

Custom is offered for Claude, Antigravity (TUI), Codex, Grok, Muse and OMP. The user supplies permission flags instead
of Farhelm's own. The launcher splits quotes and escapes into literal words and previews those words. It evaluates no
expansions.

The harness-reserved flags are the following, and no others: Grok's `--leader`, `--no-leader`, `--rules` and
`--append-system-prompt` (the same option as `--rules`), with a value separate or joined, Codex's `-p` and `--profile`
with the value separate or joined (`-pVALUE`, `--profile=VALUE`), its `--no-daemon` and
`--dangerously-bypass-hook-trust`, Claude's `--settings` with the value separate or joined (`--settings=VALUE`), and
OMP's `--append-system-prompt`, likewise. Farhelm supplies them itself, and a user's own could conflict with Farhelm's.
Grok Build 2.x's `--cwd` (separate or joined) is reserved too, because Farhelm supplies the folder. Grok would work in
another one than Farhelm shows, and trust that one (R-NGR7Y). Its refusal says to choose the folder in Farhelm. The
refusal of Grok's rules points to its rules files, which still apply (R-ANJE2). They are refused also when the current
settings would leave Farhelm's own out, since that is decided again at every start. Other flags Farhelm passes stay
allowed, such as Codex's `--enable`, OMP's `-e`, and Antigravity (TUI)'s `--settings`, which counts as the user's trust
override (R-QSBGB). Only option words before a bare `--` count; the message says Farhelm supplies the flag.

A session can hold such a flag from before it was reserved. Plain Restart and plain Replace in the app keep the saved
command. `farhelm agent clone`, `farhelm spawn --inherit-agent` and `farhelm agent replace` without launch flags or a
template also keep the saved reserved flags (R-JW1F1, R-89YGK, R-NSDWM), except that a `--cwd` in Grok Build's saved
Custom flags is refused if the copy would grant folder trust, because the approval card names a different folder
(R-FEC0R). Clone, Replace with, Restart with, templates and recent setups compose a new launch and are refused until the
flag is removed.

enforced_by: test:crates/farhelm-helm/src/launches.rs::custom_flags_refuse_the_other_options_farhelm_passes,
test:crates/farhelm-helm/src/workspace_trust.rs::a_copied_launch_cannot_trust_a_folder_named_in_its_own_flags,
test:crates/farhelm-proto/src/launch.rs::custom_flags_preserve_literal_words_and_require_a_complete_choice,
test:crates/farhelm-helm/src/launches.rs::custom_permission_words_replace_flags_on_every_supported_harness,
test:crates/farhelm-helm/src/launches.rs::grok_build_reserves_backend_options_before_the_custom_delimiter,
test:crates/farhelm-helm/src/launches.rs::codex_custom_flags_refuse_a_profile_option_before_the_delimiter,
test:crates/farhelm-helm/src/launches.rs::claude_custom_flags_refuse_a_settings_option_before_the_delimiter,
test:crates/gui/farhelm-gui/src/launcher/custom_flags_tests.rs::empty_flags_refuse_launch_and_say_why

### R-RRFDG: Custom counts as YOLO

enforced_by:
test:crates/farhelm-helm/src/yolo_guard.rs::custom_flags_require_the_yolo_gate_and_cannot_be_agent_preapproved

### R-P2C21: Where Custom words go

Templates and recent setups keep the Custom words; Clone, Replace with and Restart with allow editing them for offered
agents; plain Restart or Replace reuses the stored command. For retired agents (such as Cursor and old Grok), Clone and
Replace with show the saved Custom words read-only in the saved-launch summary and keep the launch refused until the
user switches to an offered agent or to Command; switching to an offered agent clears Custom and its words. Changing
agent type in a launcher draft clears Custom and its words, even when the new agent type also offers Custom; a later
template setting another permission clears them. In the Templates editor, changing agent type keeps Custom and its words
visible for explicit review before Save (blocking Save if the new agent type does not offer Custom, R-BKGDB), matching
how the editor preserves other fields across an agent switch (R-8RFZD); `farhelm agent template edit` likewise keeps
them. If the new agent type does not offer Custom, the edit is refused until the agent replaces or clears them. Custom
never becomes the remembered default permission.

Why: in a launcher draft the words belong to the previous agent type's command line and would be easy to launch by
mistake, and a retired agent cannot launch with edited flags; in the Templates editor preserving fields prevents an
accidental dropdown pick from wiping a template before Save.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/custom_flags_tests.rs::clone_sends_the_stored_words_then_an_edits,
test:crates/gui/farhelm-gui/src/launcher/custom_flags_tests.rs::replace_with_sends_the_stored_words_then_an_edits,
test:crates/gui/farhelm-gui/src/launcher/custom_flags_tests.rs::reset_then_another_agents_custom_starts_empty,
test:crates/farhelm-proto/src/launcher.rs::custom_templates_and_harness_switches_preserve_the_permission_contract,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::an_agent_switch_keeps_custom_words_for_review,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_clear_only_the_requested_choices, review

### R-N4N6K: The helm owns the catalog

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::composer_catalog_and_history_routes_serve_helm_owned_choices, review

### R-79PS0: Catalog policy

enforced_by: test:crates/farhelm-helm/src/launches.rs::each_catalog_family_has_one_latest_per_harness,
test:crates/farhelm-helm/src/launches.rs::an_older_astra_keeps_its_efforts_and_custom_claude_spelling,
test:crates/farhelm-helm/src/launches.rs::grok_family_keeps_the_older_id_and_uses_its_successor, review

### R-58YZZ: A typed model keeps the harness

enforced_by: test:crates/gui/farhelm-gui/src/launcher/model_tests.rs::bare_opencode_names_stay_opencode_models,
test:crates/gui/farhelm-gui/src/launcher/model_tests.rs::a_bare_opencode_name_in_another_case_is_its_catalog_row

### R-98DHP: A model can choose its harness

Choosing another harness's model from the full model list switches the harness on purpose. With no harness selected yet,
a typed known model fills in its owning harness (a bare `gpt-6-luna` picks Codex).

An experimental directly integrated variant that offers a primary harness's catalog does not make those models shared:
Antigravity (Farhelm) offers Antigravity (TUI)'s Gemini models, Antigravity (TUI) stays their owner, and a bare
`gemini-4-neon` picks Antigravity (TUI).

enforced_by: test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::model_choices_follow_their_owning_agent,
test:crates/farhelm-helm/src/launches.rs::a_retired_catalog_model_requires_an_explicit_agent,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::antigravity_acp_offers_antigravitys_models_as_its_own, review

### R-PZTP9: Family words in the model field

Every model family has a versionless name such as `sol` or `glm-flash`. Typing that name exactly in the launcher's model
field, ignoring ASCII case and any whitespace around it, highlights the family's latest model for the chosen harness,
and Enter stores its full model ID, not the family word. Without a chosen harness, a family with one owner supplies that
harness; a family with several owners asks the user to choose one. A variant borrowing another harness's catalog is not
an owner (R-98DHP). Prefixes and full IDs keep their usual model-text behavior. Model words in the template editor and
the command line are literal IDs, with no family shorthand. Launcher search treats an exact family word differently (the
launcher-composer part).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::a_family_word_highlights_and_applies_only_the_current_model,
test:crates/gui/farhelm-gui/src/launcher/typed_model_tests.rs::a_spaced_family_word_filters_and_highlights_its_model,
test:crates/farhelm-helm/src/launches.rs::catalog_families_match_the_launchers_reserved_words

### R-0WA5C: Model offered only by other agents

For a family word or current model ID offered only by other agents, the launcher says “Claude doesn't offer sol. Switch
to an agent that offers it.” If only one agent offers it, the message names that agent, as in “Codex doesn't offer
fable. Switch to Claude to use it.” A variant borrowing a catalog does not count as another agent offering it, so the
message for a Gemini model still names Antigravity alone.

In the launcher's model field, OpenCode refuses any provider prefix but its own before this check (R-DZD9X), so an ID
such as `openai/gpt-6-luna` gets that refusal and its advice to leave Model blank, even while other agents offer the
model. Saving or applying a template, and an agent's create, keep the ownership refusal (R-V8RAK, R-94924).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/model_tests.rs::opencode_checks_the_provider_before_catalog_ownership,
test:crates/gui/farhelm-gui/src/launcher/model_tests.rs::wrong_agent_refusal_names_a_sole_owner_without_listing_multiple_owners,
test:crates/gui/farhelm-gui/src/launcher/model_tests.rs::a_borrowed_catalog_is_offered_as_the_borrowers_own,
test:crates/gui/farhelm-gui/src/launcher/view_tests.rs::antigravity_acp_offers_antigravitys_models_as_its_own

### R-XB084: Older IDs as custom models

Why: it preserves existing launches that used the same spelling.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/model_tests.rs::an_older_id_is_recognized_when_typed_without_reserving_its_spelling,
test:crates/farhelm-helm/src/launches.rs::an_older_astra_keeps_its_efforts_and_custom_claude_spelling

### R-SBTHP: Older models

The launcher and template editor offer the current models first and put earlier members of each family under **Older
models**. Launcher search uses the same heading and still offers past-launch matches for older IDs.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/search_tests.rs::older_model_search_groups_known_rows_and_keeps_past_launches,
test:crates/gui/farhelm-gui/src/templates/editor_tests.rs::the_editor_groups_older_models_for_the_selected_agent

### R-8RFZD: A harness switch clears what does not fit

When switching agents in a launcher draft (including when applying a template to a launcher draft, R-05AM3), Farhelm
clears choices the new agent cannot use and clears a permission equal to the previous agent's default so a default YOLO
mode does not carry over to an agent whose default is Guarded. By contrast, the Templates editor treats each saved row
as an explicit field that stays visible until the user changes or removes it (R-BKGDB, R-1V9GY), and
`farhelm agent template edit` keeps fields it was not told to change or clear (R-FVC4K, R-WVMVV) and refuses the edit
when they do not fit the new agent type.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::a_switch_clears_what_the_new_agent_cannot_use_and_says_so,
test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::a_default_yolo_does_not_follow_to_the_next_agent,
test:crates/farhelm-helm/src/agent_requests.rs::agent_template_edits_check_retained_fields_before_approval

### R-2456G: The danger banner

When an agent switch or a template's reset to an agent's default (with or without a switch) automatically makes the
shown permission or an earlier permission in a direct sequence under R-5RZZ4 more dangerous, a red banner slides down
across the top of the launcher naming both modes and why they changed. If a template reset produced the final
permission, say that the template reset permissions to that agent's default. Otherwise, if templates applied together
end on an agent that still supports the previous mode (the first agent included), say that an earlier template switched
agents or changed permissions. In all other cases say that the new agent does not support the previous mode.

Undo restores the draft before the switch, or before applying the template or template batch. Dismiss closes the banner
and keeps the draft.

For that direct sequence, reveal the composed New form with the warning before submission and require a fresh Launch
after it appears. Dismiss never launches. Undo restores the whole pre-sequence draft (R-JAC03).

The banner lasts about eight seconds from when shown, paused while hovered, focused or held by either Restart setup save
(R-5BEXS), and is announced to screen readers. The permission control gets a thick red outline that fades after about
two and a half seconds. Under reduced motion the banner does not slide, and the outline stays, without fading, for as
long as the banner shows.

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::an_escalating_switch_shows_the_banner_and_undo_restores_the_draft,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::an_escalating_sequence_waits_for_a_fresh_launch,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::undo_restores_the_intrinsic_draft_before_the_sequence,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::a_template_reset_warns_and_undo_restores_the_original_tab,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::the_last_reset_compares_with_the_start_of_the_batch,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_reset_warns_even_in_restart_with,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::the_banner_shows_eight_seconds_unless_hovered_or_focused,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::either_setup_save_pauses_undo_with_the_remaining_time,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::dismiss_keeps_the_switch,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::under_reduced_motion_the_outline_lasts_as_long_as_the_banner,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::templates_that_return_to_the_first_agent_still_raise_the_banner,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::templates_that_end_on_another_agent_with_the_permission_say_they_dropped_it

### R-5RZZ4: The danger order

Chat and approve are safest, then smart approve and Guarded, then YOLO and custom flags. Only a move to a later group
triggers the banner, and choosing a permission directly never does. Only a template that explicitly names the final mode
at or after the last agent switch without a later default reset suppresses this warning. A reset to the agent's default
(`permissions: null`) can itself trigger the warning even without a switch.

In the open launcher, compare the final mode with the permission from before the template or batch. A template or batch
applied while the Command tab is open is compared with the permission the Agent tab kept (R-RCSSY). Choosing the first
agent triggers it only when a permission was explicitly chosen before that agent; a displayed default or a remembered
permission alone does not.

For a sequence outside the launcher ending on an agent, compare the final automatic mode with every earlier effective
agent permission after each successfully applied template, including a selected agent's default. Skip shells and the
unchosen starting default. Warn once, naming the most recent earlier mode in a safer group. For example, if a template
selects Guarded and another explicitly selects YOLO, a subsequent switch that automatically selects YOLO still warns
about losing Guarded. The comparison changes nothing about validation. A permission still needs an agent, which a
single-owner model can supply (R-Q9RWS).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::an_equally_safe_switch_raises_no_banner_but_reports_the_switch,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::a_direct_permission_choice_raises_no_banner,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::direct_sequence_compares_every_earlier_agent,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::direct_sequence_respects_explicit_modes_and_resets,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::direct_sequence_refuses_ownerless_permissions_atomically,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_template_switch_compares_the_agent_draft_kept_on_command,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::an_earlier_reset_does_not_hide_a_later_escalation,
test:crates/gui/farhelm-gui/src/launcher/escalation_tests.rs::a_template_reset_warns_and_undo_restores_the_original_tab,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_harmless_reset_is_not_an_agent_switch,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::the_last_reset_compares_with_the_start_of_the_batch,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::unchanged_permissions_and_explicit_modes_raise_no_banner,
test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::the_first_agent_escalates_only_a_deliberate_choice,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_permission_an_earlier_template_set_raises_the_banner_and_the_last_ones_does_not,
test:crates/gui/farhelm-gui/src/templates/apply_tests.rs::a_permission_only_template_after_the_last_switch_raises_no_banner

### R-RMC2Y: Permission memory

The memory is helm-wide, across every client. Direct template launches (R-JAC03) ignore it and use the chosen agent's
default unless the templates set a mode. A harness's default or a forced YOLO clears it instead of preselecting YOLO for
another harness, and a Custom launch clears it because Custom is never remembered (R-P2C21); an explicit YOLO on a
harness with a non-YOLO default is remembered.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_successful_structured_launch_remembers_its_permissions_choice,
test:crates/farhelm-helm/src/store.rs::only_an_explicit_selection_shapes_history_and_remembered_defaults,
test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::a_default_yolo_does_not_follow_to_the_next_agent

### R-XTM9M: Prefix memory

Ignoring prefix memory during a direct template launch changes nothing about what a successful launch remembers or
clears.

enforced_by: test:crates/farhelm-helm/src/store.rs::custom_agent_wrappers_are_remembered_per_registration,
test:crates/farhelm-helm/src/sessions_tests.rs::a_custom_agent_create_remembers_its_wrapper_for_that_registration,
review

### R-9ADRH: A deleted custom agent's prefix

enforced_by: test:crates/farhelm-helm/src/store.rs::deleting_a_custom_agent_forgets_its_wrapper_and_fences_late_launches

### R-KQFHG: The wrapper prefix on an agent switch

An agent switch during a direct template launch preserves even a prefix supplied by an earlier template (R-CM2KA).

enforced_by: test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::an_agent_switch_loads_its_remembered_wrapper,
test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::each_custom_agent_loads_its_own_remembered_wrapper,
test:crates/gui/farhelm-gui/src/templates/dispatch_tests.rs::an_agent_switch_in_a_sequence_keeps_the_explicit_wrapper

### R-TN5FC: Launches that leave the prefix memory alone

Agent-origin launches are the ones agents request.

enforced_by: test:crates/farhelm-helm/src/store.rs::only_an_explicit_selection_shapes_history_and_remembered_defaults,
review

### R-QGM1Z: Reset choices

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/draft_tests.rs::reset_choices_returns_to_the_remembered_permission, review

### R-6PJ1J: What counts as YOLO

Cached or older records with no permission follow the same rule.

enforced_by: test:crates/farhelm-proto/src/yolo.rs::structured_selections_are_classified_by_permission_and_sole_mode,
test:crates/farhelm-helm/src/yolo_guard.rs::old_no_flag_launches_and_their_copies_require_confirmation

### R-5F6PH: Shells have no permission mode

The explicit approval rule for an agent-supplied wrapper still applies (the agent-cli-approvals part).

enforced_by: test:crates/farhelm-helm/src/yolo_guard.rs::shell_launches_do_not_require_yolo_confirmation

### R-JKY2M: Guarded needs protocol 48

enforced_by: review

### R-NDFEJ: Asking hosts confirm YOLO

Whether a host asks is one of its host settings.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::a_yolo_create_on_a_host_that_asks_is_refused_until_confirmed

### R-YA7TT: The helm enforces the confirmation

A live permission change is independent of launch consent and never edits launch arguments. Bind the authenticated
operation to the same host connection and identity, session, viewer, run, conversation, offer revision and native
choice. Recheck eligibility at the helm and at the supervisor before dispatch. Reject stale, duplicate or alternate
writes. A fresh choice after disclosure of scope, persistence and risk suffices without a second prompt. Keep the
ordinary relay opaque (R-4DZA6).

No client can skip it: on a host that asks before YOLO launches, every create, clone, replace, replace with and restart
with that counts as YOLO and reaches the helm without the override is refused before the helm sends a launch or restart
request to the supervisor.

enforced_by: test:crates/farhelm-proto/src/direct_agent/tests.rs::permission_choices_belong_to_one_live_offer,
test:crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs::permission_authority_ends_with_its_own_viewer,
test:crates/farhelm-supervisor/src/service/handlers.rs::permission_commands_require_the_viewers_connection_and_save,
test:crates/farhelm-helm/src/sessions_tests.rs::a_late_permission_reply_survives_an_older_refresh,
test:crates/farhelm-helm/src/sessions_tests.rs::a_yolo_create_on_a_host_that_asks_is_refused_until_confirmed,
test:crates/farhelm-helm/src/sessions_tests.rs::restart_with_yolo_rejects_a_stale_connection_before_dispatch

### R-B42JS: Agents cannot start YOLO or command launches there

R-8C1PK is the agent rule in full.

Why: an agent's assertion cannot be checked.

enforced_by: test:crates/farhelm-helm/src/agent_requests.rs::the_agent_yolo_rule_refuses_without_a_card,
test:crates/farhelm-helm/src/yolo_guard.rs::the_agent_rule_vouches_only_for_launches_farhelm_composed

### R-XJ5AA: No YOLO override on the command line

Whatever the request claims.

enforced_by: test:crates/farhelm/src/main.rs::the_yolo_override_is_refused_under_both_names

### R-1QBY8: The YOLO question

The confirmation is shown with the control or surface that started the launch, scrolled into view when it takes focus
(R-V6G9Y). It names the host and explains the launch's classification. A saved YOLO permission, an agent whose supported
choices all count as YOLO, unverified custom flags, and a command asserted to be YOLO each get an explanation. Farhelm
retries with the override only when the user confirms.

A plain Replace's question has one place at a time. While the session is not open, that place is the session's row,
whichever control asked, so the question is in view only while the sidebar lists that row. While the session is open, a
question asked from its top or its recovery card stays there, and one asked on the row shows on the row while the
sidebar lists it, and otherwise at the top of the open session or on its recovery card (for example, a filter leaves the
row out, its group is collapsed, or Hosts is open). A row that is only scrolled away keeps its question. When the
question moves, it takes focus from no other control. An answer that holds focus keeps it and stays in view (R-ZQ9X6),
unless what the user did to move it puts focus elsewhere, as opening another session does (R-CAC7H).

enforced_by: test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::each_yolo_launch_gets_its_own_reason,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_yolo_question_that_takes_focus_scrolls_its_row_into_view,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_yolo_question_below_its_rows_last_line_is_scrolled_into_view_too,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_rows_yolo_question_shows_at_the_open_session_while_its_row_is_not_drawn,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_hidden_rows_yolo_question_shows_in_the_recovery_card,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_question_too_tall_for_the_recovery_card_keeps_its_focused_answer_in_view,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_yolo_question_keeps_focus_when_its_row_goes,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_focused_yolo_question_returning_to_a_far_row_is_scrolled_into_view,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_yolo_question_too_tall_for_the_list_shows_its_answers_when_it_returns,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::tab_shows_every_control_of_a_row_whose_question_is_too_tall,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::tab_shows_every_control_of_a_row_with_a_tall_question_asked_at_the_top,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_row_that_is_only_scrolled_away_keeps_its_yolo_question,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_yolo_question_for_a_hidden_row_leaves_focus_with_a_user_who_moved_on,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::an_unfocused_yolo_question_returning_to_a_far_row_moves_nothing,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::opening_another_session_leaves_a_moved_yolo_question_behind,
test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::cancel_starts_nothing_and_keeps_the_launcher

### R-V6G9Y: The question's answers

The answers read, in order: Cancel, the guarded option when offered, the outlined permanent YOLO answer, then the filled
one-time YOLO answer. Tab follows the same order.

Exception: a plain Replace's question, which arrives after its reply, takes focus only if the user has not moved on
since answering Replace (the keyboard-focus part).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::a_yolo_refusal_asks_the_question_with_cancel_focused,
test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::the_plain_replace_question_leaves_focus_once_the_user_moved_on,
test:crates/gui/farhelm-gui/src/prompt_tests.rs::the_yolo_question_does_not_open_as_a_layer

### R-M95NG: Which connection a YOLO answer covers

This applies to New, Clone, Replace with and Restart with. On a host that reports no installation identity, after a wake
or reconnect the user launches again to answer for the new connection. On a verified installation, both the one-time
answer and Stop asking can carry through a wake (of a suspended host or a stopped container, R-0AXBD) or a reconnect to
that same installation once the launcher has shown it; Stop asking saves the host setting on the helm first, then wakes
and launches (R-W3WBW).

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::an_unverified_yolo_answer_cannot_follow_a_reconnect,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::new_keeps_one_yolo_confirmation_through_wake,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::new_stop_asking_carries_through_wake,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::a_stale_yolo_answer_cannot_wake_a_replacement_installation

### R-W3WBW: Stop asking

The answer sets the host exactly as its settings would, then retries with the override. If changing the setting fails,
the confirmation stays up with the reason. If an edit has already taken the confirmation away, the launcher gives the
reason instead (R-Y0FQK).

enforced_by: test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::the_permanent_answer_stops_asking_then_launches,
test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::a_failed_stop_asking_starts_nothing_and_keeps_the_question,
test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::a_failed_stop_asking_after_an_edit_says_so_in_the_launcher

### R-Y0FQK: A launch that changed under the answer

Before the host setting is written, the launcher writes nothing and gives the reason the launch cannot go ahead. Once
the host has saved the setting, it says that the host now starts YOLO sessions without asking, beside any newer question
or refusal, until the next edit or launch. If saving the setting failed after an edit took the question away, the
launcher gives that reason in the same place and for as long.

For a connected managed checkout, a different folder from the first request counts as a changed launch for every
approving answer. Stop asking checks the folder before saving and again before launching, waiting for a pending preview.
A mismatch at either check asks the user to review the folder and press Launch again. If the setting was saved, leave it
saved and report that separately from the refusal. A failed save follows R-W3WBW. Only an answer that starts a wake of
the verified installation from a frame offering allocation after wake may use a newly allocated folder.

An answer to plain Replace's question that starts a session covers only the launch and host that the question showed,
and the reason appears on the session while Farhelm still shows it
(`crates/gui/farhelm-gui/src/session_list/CONTRACT.md`, R-WCVME). Accepted gap: while the window neither lists the
session nor has it open, no message says that the setting was saved (R-WCVME).

enforced_by: test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::stop_asking_checks_the_folder_before_saving,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::stop_asking_rechecks_the_folder_after_saving,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::stop_asking_says_what_it_saved_when_the_preview_after_its_wake_fails,
test:crates/gui/farhelm-gui/src/launcher/checkout_tests.rs::taking_the_typed_name_again_keeps_the_pending_approval,
test:crates/gui/farhelm-gui/src/launcher/wake_tests.rs::stop_asking_says_what_it_saved_when_the_launch_after_its_wake_is_refused,
test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::a_stale_permanent_answer_does_not_write_after_reconnect,
test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::a_failed_stop_asking_after_an_edit_says_so_in_the_launcher,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::an_approving_answer_sends_nothing_once_the_source_changed,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::a_change_after_the_setting_was_saved_says_the_host_no_longer_asks,
review

### R-F8ZQN: The guarded alternative

In the session launcher, the guarded answer starts the same launch guarded, without YOLO confirmation.

enforced_by: test:crates/gui/farhelm-gui/src/launcher/yolo_tests.rs::only_an_explicit_yolo_choice_offers_guarded,
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::restart_with_offers_guarded_only_when_it_changes_the_launch

### R-W7PNN: Replace as guarded instead

This includes older agent launches classified as YOLO because their mode is missing or unsupported. The guarded answer
uses Replace with to compile the same agent, model, effort and wrapper in Guarded, using the destination's workspace
trust policy. It keeps the source host and directory, uses the source's current title, and keeps the original Delete
precondition. It sends no YOLO consent and no host-setting write. Custom flags and commands get only the YOLO answers,
with no guarded alternative. What plain Replace launches is R-QK6P5.

enforced_by:
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::guarded_answer_replaces_with_the_saved_choices_and_delete_guard,
test:crates/gui/farhelm-gui/src/session_list/lifecycle_tests.rs::replace_with_saved_custom_flags_offers_no_guarded_answer

### R-T8V44: Plain Restart does not ask again

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::own_host_permission_preserves_yolo_refusals_and_plain_restart, review

### R-JW1F1: Copies of the stored command

enforced_by: test:crates/farhelm-helm/src/yolo_guard.rs::old_no_flag_launches_and_their_copies_require_confirmation

### R-MHZA5: New choices for a missing mode

enforced_by:
test:crates/gui/farhelm-gui/src/launcher/restart_with_tests.rs::guarded_over_an_older_launch_with_no_permission_is_an_edit,
review

### R-3WWNF: Where workspace trust comes from

The switches add per-launch trust overrides (CLI flags for Muse, Pi, Grok Build and Codex (Farhelm), per-session profile
for terminal Codex). The old remembered trust value is neither read nor written. Claude's switch permits a settings edit
for terminal Claude only. Claude (Farhelm) requires it on every start and never edits Claude's trust file (R-83Q6H).

enforced_by: test:crates/farhelm-helm/src/store.rs::workspace_trust_memory_is_inert_for_all_admitted_launches,
test:crates/farhelm-helm/src/sessions.rs::settings_supply_workspace_trust_for_new_launches,
test:crates/gui/farhelm-gui/src/launcher/request_tests.rs::a_stored_trust_choice_is_never_sent_again

### R-ZTZX0: The destination's policy

The policy is resolved per destination, not copied from the source.

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::create_normalizes_workspace_trust_at_destination_dispatch,
test:crates/farhelm-helm/src/sessions_tests.rs::replace_with_normalizes_workspace_trust_before_create_and_delete,
test:crates/farhelm-helm/src/sessions_tests.rs::restart_with_normalizes_workspace_trust_before_named_resume,
test:crates/farhelm-helm/src/agent_requests.rs::ordinary_agent_create_and_spawn_normalize_trust_before_approval_and_dispatch

### R-VP1QF: Inherited spawns

An inherited spawn is an agent-requested spawn that inherits its source's launch.

enforced_by:
test:crates/farhelm-helm/src/agent_requests.rs::inherited_spawn_normalizes_trust_before_approval_and_dispatch

### R-WCNA4: Own sandboxes and containers trust automatically

Grok saves the trust it gets this way in its home there (R-NGR7Y, R-AHMF8).

enforced_by: test:crates/farhelm-helm/src/workspace_trust.rs::disposable_launches_grant_each_supported_harness_trust,
test:crates/farhelm-helm/src/sessions_tests.rs::disposable_restart_with_and_replace_with_apply_workspace_trust

### R-DAWVX: Other hosts follow Settings

The per-agent switches in Settings decide which overrides Farhelm supplies. For both Codex agents this is the Codex
switch (R-ZED3J).

enforced_by: test:crates/farhelm-helm/src/sessions_tests.rs::a_persistent_sandbox_uses_its_workspace_trust_setting,
test:crates/farhelm-helm/src/sessions.rs::settings_supply_workspace_trust_for_new_launches

### R-6CA7Y: Custom flags and trust

Known gap: the check is best effort, so an unrecognized override in Custom flags can coexist with Farhelm's per-launch
trust override.

Grok's own `--trust` is not such an override, since it asks for the same thing (R-NGR7Y).

enforced_by: test:crates/farhelm-helm/src/launches.rs::custom_trust_detection_respects_option_boundaries,
test:crates/farhelm-helm/src/workspace_trust.rs::codex_custom_trust_option_suppresses_automatic_trust

### R-JRBR8: Reused commands keep their trust

Keep the saved choice. For Claude (Farhelm), check both current switches before acting (R-83Q6H, R-VMD4Q). Either can
prevent the start.

enforced_by:
test:crates/farhelm-helm/src/sessions_tests.rs::plain_replace_retains_stored_workspace_trust_and_historical_words

### R-ZASES: Settings folder-trust scope disclosure

The switch lets a repository's hooks, settings and commands run without a question, so its help has to say where that
consent reaches. The help may be shortened or reworded, but it keeps all four points:

- The switch covers agent launches on local hosts, SSH hosts and persistent sandboxes created with Add host (R-DAWVX).
  It does not cover Command launches.
- It covers New, Clone, Restart with, Replace with and launches an agent requests (R-ZTZX0), and Replace as guarded
  instead (R-JRBR8), with a warning that an agent whose requests are approved automatically can choose any folder.
- A session's own sandbox or container trusts its folder automatically whatever the switch says (R-WCNA4), unlike a
  persistent sandbox created with Add host.
- Plain Restart and a Replace in the app that reuses the saved command keep the saved trust choice (R-JRBR8), unlike
  Restart with, Replace with and any Replace an agent requests (R-ZTZX0).

On Claude's page, distinguish terminal Claude Code from Claude (Farhelm) in the visible help and the switch's accessible
description. Claude (Farhelm) requires the switch on every start, including Restart and Replace, and runs only on local
and ordinary SSH hosts.

enforced_by: test:crates/gui/farhelm-gui/src/settings/tests.rs::every_trust_switch_says_which_launches_it_covers

### R-Q301Y: Retries and trust

Accepted gap: this includes a keyed retry across the workspace-trust upgrade when the original attempt used a symlink
and stored its canonical path.

enforced_by: review

### R-84Y3C: Trust questions Farhelm does not answer

enforced_by: review

### R-7X2TV: Unknown trust is not off

The corrective read is the one after a failed trust save.

enforced_by:
test:crates/gui/farhelm-gui/src/settings/tests.rs::a_failed_trust_read_leaves_the_switch_unavailable_with_its_reason

### R-ND4KD: Claude's hint

The hint is R-45MFK's band.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::a_plain_folders_agent_terminal_shows_the_claude_band

### R-AB9VF: The other agents' hints

They show the same nonmodal discovery hint as Claude's band (R-45MFK) while their recognized trust question is current
in the agent terminal. Only structured agent launches get it. A Command launch can ask the same question, but the switch
doesn't cover it (R-ZASES), so the hint would send the user to a setting that can't help.

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::codexs_band_is_its_own,
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::muses_band_is_its_own,
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::antigravitys_band_shows_in_an_ordinary_directory,
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::groks_band_says_grok_remembers_the_answer

### R-HBHEW: Hints only where trust follows Settings

This covers Claude's hint and the other agents'.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::the_hint_applies_only_when_the_hosts_trust_follows_settings

### R-45MFK: Claude's band

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::every_condition_withdraws_the_band_on_its_own,
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::the_band_reads_trust_then_shows_above_the_terminal_without_taking_focus

### R-1SNM2: How the band shows

It is announced to assistive technology without taking focus, and its explanation of automatic answering comes with
caveats.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::the_band_reads_trust_then_shows_above_the_terminal_without_taking_focus,
review

### R-FX96Y: The band's actions

**Settings and caveats** opens Claude's Settings page at its trust switch. **Don't show again** stores a shared
dismissal, reversible beside the switch. **×** hides only the current occurrence, until the question leaves the screen.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::dont_show_again_stores_the_shared_dismissal,
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::hide_lasts_until_the_question_leaves,
test:crates/gui/farhelm-gui/src/settings/tests.rs::the_trust_hint_entry_point_focuses_its_agents_switch_once_known

### R-RR75A: The other agents' hint actions

Settings opens at that agent's switch on its Settings page.

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::codexs_band_is_its_own, review

### R-YP0AY: Per-agent dismissals

enforced_by:
test:crates/farhelm-helm/src/checkout_config.rs::agent_trust_routes_are_independent_and_keep_claude_compatibility,
review

### R-436ME: Changes elsewhere show live

A change made in another window or client updates the hint band as it happens.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::the_band_follows_only_the_stored_dismissal,
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::closing_settings_reads_trust_again, review

### R-FPC4P: A failed read is not an off switch

So a hint is never shown on that basis.

enforced_by: test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::only_the_newest_trust_read_counts, review

### R-0G3BT: A failed Don't show again

A failed **Don't show again** save restores the band with an adjacent error while that session is still shown; leaving
the session drops the error. If the corrective settings read also fails, only the save error appears, without the normal
explanation or its actions, until trust is known to be off again. A stored dismissal also drops the error.

enforced_by:
test:crates/gui/farhelm-gui/src/session_pane/trust_band_tests.rs::a_refused_dont_show_again_says_so_only_while_its_session_is_open,
review

### R-CJ2QS: A late failure is only logged

Why: that session's adjacent error has no place to appear.

enforced_by: review

### R-T9ZDC: Older snapshots have no hint evidence

These are snapshots written before the per-agent hint evidence existed.

enforced_by: test:crates/farhelm-proto/src/lib.rs::workspace_trust_hint_defaults_off_and_roundtrips_independently,
review
