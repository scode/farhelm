# Agent kinds: internals

Rules for changing the supervisor's per-harness layer: the kind seam, the Claude workspace-trust edit, the screen
readers and their captured fixtures, the conversation locators, each kind's hook injection shape and the switch that
turns injection off, and the reporter integrations. Before adding or changing per-harness behavior, read the module docs
of `crates/farhelm-supervisor/src/agent_kind/mod.rs`, which map where each per-harness answer lives. Several rules here
cover per-harness code that runs elsewhere in the supervisor (the launch shim, teardown, capture passes); they sit here
until the harness crate exists.

## Summary

**The kind seam**

- R-K84W7: A legacy session goes through the previous release's injection (`AgentIntegration::inject_hooks`, with its
  shape checks and `env` prefix).
- R-7PZ55: Outside legacy injection only OMP attribution, Codex's home probe (R-3E2NR, program word to run), Claude
  (Farhelm)'s exact adapter command check (R-9GVWJ) and the `{farhelm_args}` of terminal Claude and Grok read the
  command. Terminal Claude skips hooks for literal `--settings` or `--settings=…` before `--` (past any agent wrapper,
  R-ESR6G). A declared Grok command gets `--no-leader` unless its Grok has a literal backend option or has the
  placeholder after its bare `--` (R-SJG9F). Any Grok launch goes without Farhelm's instructions when its Grok has a
  literal rules option or has the placeholder after a bare `--` (R-ANJE2). None infers YOLO, agent type or resume.
- R-89EZQ: Codex's `--no-daemon` precedes the hook flags in its `{farhelm_args}` and is absent from `hook_argv` and the
  frozen legacy injection (known gap in detail).
- R-Z5CJW: Launch composition sees only the Codex endpoint descriptor or an instruction to restore Claude Code's
  endpoint. Terminal Codex selects the `farhelm` provider even with hooks off, using `env_key` only with a bearer. Codex
  (Farhelm) refuses a configured Codex endpoint.
- R-3E2NR: A structured terminal Codex launch's profile comes with a home probe of the launch's own program and wrapper
  prefix running only `app-server --listen stdio://`, never the agent's flags, prompt or `{farhelm_args}`; a command
  launch declared as Codex carries no probe and uses login-shell home resolution (R-T7RS3).

**The Claude workspace-trust edit**

- R-R9Z44: A structured terminal Claude launch freezes its trust choice in the launch selection; the shim gets a
  default-off trust flag derived from it.
- R-MJSN5: The shim finishes checkout preparation and enters the final directory, then applies the trust edit with the
  login shell's configuration environment, before exec.
- R-BV49B: The shim accepts older launch specs that carry the obsolete checkout-preparation flag, and ignores the flag.
- R-T163W: The launch-time edit compares canonical paths from the login shell and refuses the home directory and every
  parent of it, including the filesystem root.
- R-TFCYF: For exactly the home directory, an existing true trust entry satisfies the launch with no write, lock,
  cleanup record or warning.
- R-7DXMB: The edit targets the configuration file Claude itself would select (precedence in detail) and never creates
  an absent one.
- R-CYWCE: The edit takes Claude's own `<selected-config-path>.lock` mkdir lock, even for a symlinked config, replacing
  the target and keeping the symlink.
- R-EW2HJ: Launch and post-Delete edits retry a contended lock for 12 seconds, startup cleanup tries once, and neither
  ever takes over a lock.
- R-2BRQF: The edit reads at most 16 MiB of a regular file under the lock, requires object-shaped JSON, and changes only
  `hasTrustDialogAccepted`.
- R-0CTX6: The configuration is replaced atomically through a same-directory temporary file with the original mode,
  fsynced before and after the rename.
- R-WST2G: Publication refuses when the target or lock was replaced or the lock has been held four seconds.
- R-Q2RKB: A trusted Claude or Grok Build launch that created a managed checkout durably records the trust entry for
  removal in the checkout's Ready record before the entry is written. Without the record Claude's edit is skipped; Grok
  starts with its trust anyway.
- R-BRTEW: Trust removal after a confirmed archive or missing-source retirement runs off the Delete reply path and holds
  directory admission until it settles.
- R-3JDHA: A checkout with no trust record keeps ordinary metadata cleanup; a refused archive or an unarchived release
  keeps its trust.
- R-M0Y0W: A successful removal clears the trust record before private metadata cleanup; a failed one is logged and
  keeps the record.
- R-BKYK1: Exclusive startup retries retired trust records only when the original path is absent and no active registry
  row claims it.
- R-SC1RK: Accepted gap: recovering an interrupted archive removes the trust entry even if a different folder now
  occupies the path, so the agent may ask again there.

**Trust questions on screen**

- R-R1C0V: Claude's trust-question detection recognizes only the captured question, its answers and footer, never an
  ordinary input box.
- R-PQ813: The Codex, Muse, Grok Build and Antigravity trust recognizers require the dialog's choices and current
  footer, pinned to captured or live-seen vendor menus (list and accepted gap in detail).

**Screen readers and their fixtures**

- R-K29Q0: The Claude Code and Codex readers answer from recognized vendor content, preferring instruction text over
  decoration, because idle redraws fool change counting.
- R-SGKRV: Claude reads as working from a timed spinner (including compaction and Stop hook forms, shape in detail)
  among the six nonblank lines above its ruled `❯` input box, or a background-wait announcement on the last nonblank
  line before the box (accepted gap in detail).
- R-WA0GF: Accepted gap: Claude reply text shaped like a spinner line just above the input box reads as working.
- R-H5DBS: The Codex reader also reads the terminal title, where Codex shows a Braille spinner for a whole turn. Grok
  Build's does too (R-CYJAB); other readers do not ask for the title.
- R-B2YZD: In the dedicated readers a waiting prompt wins over a busy indicator, and a recognized screen with no state
  reads "can't tell" so the previous reading stands.
- R-H5FRR: Muse's recognized trust, question and shell approval menus read Waiting ahead of work and rest. The model
  picker reads Unknown. Unfamiliar layouts and text indistinguishable from a dialog or draft can mislead the reader
  (accepted gaps in detail).
- R-CYJAB: Grok Build's reader finds a question by its place at the bottom of the screen: a card where the composer
  would be, the plan approval label on the composer's border, or the startup trust question. The title shows work but
  never proves a wait. The session sidebar is removed first (accepted gaps in detail).
- R-554ZY: The dedicated readers' rules are held to real screens captured from the vendors' current releases, except
  layouts no capture shows yet, held to hand-made or assembled screens until captured (accepted gap; cases in detail).
- R-A47QM: Reader rules are tested against captures under `crates/farhelm-supervisor/tests/fixtures/screens/`,
  re-captured in a real terminal host; captures made in tmux before November 2026 stay.
- R-JBW6Q: Keep Muse 1.4.10-R6427.1 as trust-question evidence. Both 1.4.14 and 1.5.1 cover trust, work and rest. The
  1.5.1 captures also cover a shell approval, a question and the model picker.
- R-4RG51: Permission-footer grids live under `crates/farhelm-supervisor/tests/fixtures/status-lines/`, apart from the
  activity fixtures, each with its vendor version and capture date.

**Claude's transcript locator**

- R-XT70F: Until a finished turn is recorded for a conversation (R-KFY26), admission may store the `transcript_path`
  Claude reported for it beside the ID as a `claude:` locator; the path comes only from the report, never from Claude's
  directory layout.
- R-070EM: The transcript path exists only so Restart can tell whether Claude saved the conversation; the ID stays the
  resume selector.
- R-Q3FKG: The `claude:` locator is built only after every raw-ID check, and an unusable path stores the bare ID, so the
  path never costs capture.
- R-JRR28: Only Claude's positional policy stores a transcript locator; Muse, Antigravity and custom agents keep plain
  IDs.
- R-V4QDG: Every kind checks a raw report with `accepts_reported_conversation` and a stored value read back with
  `accepts_stored_conversation`, so a Claude hook cannot submit a `claude:` token while a stored Claude value may be
  either form.
- R-HW1VY: Claude's transcript is never verified as a record: it has no locator vendor and does not verify its resume
  target.
- R-MY1TD: Bare Claude IDs (R-D91AD) stay resumable, and stay bare for later reports of the same conversation; a capture
  moving from locator to bare ID for the same conversation posts no notification.

**Codex's transcript locator**

- R-893NT: A versioned `codex:` locator binds the runtime session ID to an absolute transcript path and a separately
  verified persistent thread ID.
- R-B30XK: The Codex transcript's first complete record must be root `session_meta` with source `cli`, `exec` or
  `vscode`, read by a bounded no-follow regular-file reader.

**Grok's transcript locator**

- R-YXH2N: A bounded `grok:` locator stores UUID, optional absolute reported evidence path with unambiguous format,
  canonical event timestamp and readiness. Transitions run under the claim after a row reload.

**Hook injection**

- R-YD5T9: Hook injection shapes: Claude `--settings`, terminal Codex's trust bypass and `--enable hooks` after
  `--no-daemon` with its hooks in the per-launch profile, Muse `-c hooks=<JSON>` (list in detail).
- R-KRQ5X: Legacy sessions from before launch kinds keep the old appended injection and skip it, with a logged reason,
  for conflicting argv shapes (list in detail).
- R-TNYV2: The per-launch hook-trust bypass is accepted only until hook installation becomes an explicit, user-accepted
  step; then launches stop passing it.
- R-W4C4Z: Claude's, Codex's and Muse's Stop hooks carry no instructions announcement; only SessionStart adds it.
- R-QGPGP: `FARHELM_AGENT_HOOKS`, read once at supervisor start, turns hook injection and Grok and Antigravity hook-file
  setup on for all kinds (`all`, unset or empty), none (`none`) or only the listed kinds.

**Persistent hook files**

- R-EDK1T: When a launch opted in (R-8637G) and the host's hook policy allows setup, the supervisor, before starting the
  terminal, resolves the hook directories from its own `HOME` and `GROK_HOME`, creates them, and atomically replaces
  each file that differs.
- R-64K90: A hook-file install error goes to the reporter setup notification and setup result, a host policy that
  disables setup records only a reason, and either way the launch proceeds.

**Goose and Pi**

- R-6PWJR: The Goose and Pi integrations never scan vendor state.
- R-EEHQN: A fresh Goose launch registers one stdio MCP server `farhelm-reporter`; a resumed launch adds no second
  reporter and supplies only the current launch's controls.
- R-EAW2W: Pi loads a versioned TypeScript extension that Farhelm materializes with private permissions under its state
  directory, and writes again when the file there is empty or cut short.
- R-HDRT8: The Pi extension serializes its `session_start` and `agent_end` reports; it includes the exact absolute path
  of the session file only after Pi has persisted that file.
- R-SY25Z: The database keeps a bounded, versioned Pi locator (ID plus optional file); listing and status inspect only
  that token.
- R-EXQ3H: Only Resume opens the Pi file and checks its first `type=session` record. A failed check, but not a read
  error (R-ATR1C), compare-and-replaces the exact locator and generation with a same-ID fileless one. A missing file
  notifies only if the replacement won.

**Refreshing hook reports**

- R-GFACF: Before serving an offer, capture passes reconcile each integration's hook-reported conversation with its
  durable row without opening vendor files. Update the mirror only if its identity is unchanged. The ticker skips busy
  claims and Restart waits.
- R-80J9M: Accepted gap: an identity that changes away and back during a capture pass's read can leave a stale offer
  until the next pass; Restart always checks the durable identity.

**OMP**

- R-9T27D: OMP is a report-only integration with no scanning of its record root, implemented beside the Goose and Pi
  pair.
- R-2RD14: A stored locator is parsed as the vendor its session's stored kind expects, never by sniffing the prefix.
- R-HN4DH: Every path that takes a plain conversation ID rejects all reserved locator prefixes through one shared check
  that does not decode JSON first.
- R-ZQWWJ: OMP's header parser is separate from Pi's first-record rule, which stays exactly as strict as before.
- R-NRX8Z: For a legacy session, an OMP-specific interactive-shape classifier decides which OMP launches get the
  extension; Pi's classifier is unchanged.
- R-QA4HN: The OMP extension reports only from the interactive context; a child-shaped callback is a complete no-op
  (details in detail).
- R-R1FB5: An OMP report with no file carries `session_file: null`, and such a report withdraws the old resume target.
- R-YRVXA: OMP reports are serialized so a slow report about an older conversation cannot win.

**Custom agents**

- R-E6S7X: The public custom reporter shares the hook drop-file path and the credential and ancestry capture.
- R-EHGH1: Custom-agent admission uses the version-0 positional pin, skipping the custom reporter and its five-argument
  shell trampoline; a recorded ancestor can correct a child pin.
- R-H04DG: A structured launch that disabled reporting refuses capture, even if it supplied a resume command.
- R-NT6TF: The custom agent integration has no missing-report timer.

## Rules

### R-K84W7: Legacy injection stays

A legacy session is one launched before launch kinds.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/muse.rs::muse_legacy_injection_preserves_user_hook_overrides,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::extra_instructions_ride_the_legacy_injection_once_where_instructions_are_delivered

### R-7PZ55: The only command-line readers

OMP's process attribution (`classify_omp_launch`) reads the program word of every OMP launch, new ones included, to
choose how the running process is matched to the session. Codex's home probe (R-3E2NR, `home_probe_argv` in
`crates/farhelm-supervisor/src/service/core.rs`) also takes a structured Codex launch's composed program word, with any
wrapper prefix before it, but only to run it with the probe's own arguments; it decides nothing from the word. The
`env`-prefix helpers in `farhelm_proto::yolo` stay for legacy injection and OMP's process attribution.

For Claude (Farhelm), accept only the adapter command composed from the selected wrapper. Its final argument is the
host's slot (R-CDEEH).

On start and resume, terminal Claude's `{farhelm_args}` expansion checks literal words in a declared command or stored
agent launch. It skips the hook for `--settings` or `--settings=…` before the first bare `--` (R-ESR6G). On agent
launches the scan starts after `wrapper_prefix_words` (R-85Y2P). Grok's check (`grok_command_needs_a_backend`) reads
only declared commands. It takes the words of the simple command that holds the placeholder from the Bash grammar
(`farhelm_proto::command_shell::command_holding`), and looks after every word before the placeholder that names `grok`,
each time up to a bare `--`. Once `grok_program` finds the program, that Grok's own `--` ends the search (R-SJG9F). It
proves nothing about the backend that actually runs (R-ZWC3B).

The check that keeps Farhelm's instructions out (`leaves_out_instructions`) reads a declared command the same way. It
looks for a rules option, and for the placeholder itself after the `--`. On agent launches it takes the words after
`wrapper_prefix_words`. Saved Custom flags can have the option from before it was reserved (R-QTED7), and the
placeholder after `--` from before R-DHX8N moved it.

No reader infers YOLO, agent type or resume.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::farhelm_args_expand_at_the_placeholder_per_kind_phase_and_setting,
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::a_declared_grok_command_gets_a_private_backend_unless_it_picks_one,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::instructions_stay_out_of_a_declared_grok_commands_prompt, review

### R-89EZQ: Where Codex's `--no-daemon` sits

Beyond R-RA9ED (a Codex session's commands stay in that session's environment and process ownership): the flag precedes
the hook flags and `--profile` in `CodexIntegration::farhelm_args`, preserving the hook decision's hooked verdict and
exact log decision.

Known gap: the flag is absent from `hook_argv` and from the frozen legacy injection, so a legacy session can still use
the shared server when hooks are off or its hook injection is skipped, including for a bare `--`.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_no_daemon_preserves_the_hook_decision

### R-Z5CJW: The Codex endpoint in launch composition

Terminal Codex Start and Resume select the `farhelm` provider in their per-launch profile (R-46AQ9) even when session
hooks are disabled. The profile names the token's environment variable and never holds the token. Codex (Farhelm)
refuses the endpoint before launch preparation (R-ZVWEX).

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_recipe_endpoint_is_independent_of_hooks,
test:crates/farhelm/tests/e2e/host_creates.rs::codex_recipe_endpoint_follows_start_and_resume_without_serializing_the_bearer

### R-3E2NR: Codex's home probe

This probe belongs to terminal Codex. Codex (Farhelm) runs the app server itself and has no profile to place.

Beyond R-T7RS3 (the profile goes into the home Codex reports when asked) and R-JNRYZ in the launch module (how the shim
runs a probe): `CodexIntegration::farhelm_args` returns, beside a non-empty profile, the recipe `codex::home_probe` (the
`app-server --listen stdio://` arguments, an `initialize` request naming Farhelm and its version, the pointer
`/result/codexHome`, and advice naming `app-server`). That advice ends the launch's error when Codex or its wrapper ran
without answering. R-JNRYZ says which failures leave it out.

The supervisor's launch preparation composes the argv from the command it has just composed (`home_probe_argv` in
`crates/farhelm-supervisor/src/service/core.rs`): an unwrapped structured launch runs its program word (after the
custom-program expansion and the fills), a wrapped one runs the raw prefix and that word through `bash -c` as the real
launch does, and a command launch returns no probe, since its text is never read (R-V7NRR) and the shim resolves its
home from the login shell instead (R-R2YMX). No profile, or a command launch, means no probe. The code comments in
`codex::home_probe` carry the reasons, which the maintainer required them to state.

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::codex_profiles_carry_a_home_probe_of_the_launchs_own_program,
test:crates/farhelm-supervisor/src/service/core.rs::home_probe_argv_runs_the_composed_program_word

### R-R9Z44: The terminal Claude launch freezes its trust choice

For terminal Claude the choice is frozen in `LaunchSelection.workspace_trust`. From it the supervisor derives
`LaunchSpec.claude_workspace_trust` for the shim; that field defaults off, so a spec without it applies no trust.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::claude_trust_launch_is_opt_in_and_best_effort_after_ready,
review

### R-MJSN5: When the shim applies trust

Beyond R-83Q6H: the configuration environment (`HOME`, `CLAUDE_CONFIG_DIR` and so on) is the one the login shell sets.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::plain_claude_launch_applies_saved_workspace_trust_before_exec

### R-BV49B: Older specs carry an obsolete flag

The flag is an earlier trust-related field of the on-disk launch spec.

enforced_by: review

### R-T163W: Home and its parents are refused

Beyond R-40REP: the shim compares the canonical project key with the canonical home directory taken from the login
shell.

Why: Claude inherits trust in subdirectories, so trusting home or a parent of it would trust everything below.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_resolves_only_projects_outside_the_home_ancestor_chain

### R-TFCYF: An already trusted home needs nothing

Beyond R-40REP: the resolver may check the selected configuration's existing entry for the home directory with a bounded
read.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::an_already_trusted_canonical_home_needs_no_edit

### R-7DXMB: The configuration file Claude would select

The precedence Claude follows (the version it was observed in is in this module's history):

- `CLAUDE_CONFIG_DIR`'s `.claude.json`, or `~/.claude.json` when `CLAUDE_CONFIG_DIR` is not set;
- a nonempty legacy `<config-dir>/.config.json` takes precedence (`<config-dir>` defaults to `~/.claude`);
- an empty but unwritable legacy file also wins when the modern file is absent;
- a nonempty custom OAuth setting selects `.claude-custom-oauth.json` instead of `.claude.json`.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_config_resolution_matches_vendor_precedence,
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::removing_trust_from_a_missing_config_is_nothing_to_do

### R-CYWCE: Sharing Claude's lock

Claude uses the lock beside the selected path even when that path is a symlink, so Farhelm takes the same mkdir lock,
replaces the canonical target file and keeps the symlink itself.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_round_trip_preserves_other_keys_mode_and_symlink

### R-EW2HJ: Waiting for the lock

Beyond R-N049R: "takes over" means stealing the lock, whether stale or not.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_waits_then_refuses_foreign_lock,
test:crates/farhelm-supervisor/src/service/teardown.rs::claude_trust_startup_skips_busy_lock_and_recovers_later

### R-2BRQF: What the edit may read and change

Beyond R-7B6RE (only that directory's trust key, by atomic replacement): the configuration, its `projects` value and the
project entry must be JSON objects. For the opt-in, a missing `projects` object or project object is created. Removal
deletes only that key and keeps the surrounding objects, even when they become empty.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_refuses_non_objects_and_leaves_no_debris,
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_round_trip_preserves_other_keys_mode_and_symlink,
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_round_trip_preserves_unrelated_number_values

### R-0CTX6: The atomic replacement

The temporary file receives the original file's mode, is written and fsynced, and is renamed over the target; the
directory is then fsynced. Temporary files and locks Farhelm owns are cleaned up on error.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_round_trip_preserves_other_keys_mode_and_symlink,
test:crates/farhelm-supervisor/src/agent_kind/claude/trust.rs::trust_refuses_non_objects_and_leaves_no_debris

### R-WST2G: Publishing before the lock goes stale

Why: four seconds leaves margin before Claude's ten-second stale-lock threshold.

enforced_by: review

### R-Q2RKB: Recording the trust entry for removal

Beyond R-GBBY9: the shim stores the canonical configuration file, the selected lock alias and the canonical project key
in the checkout's existing Ready record, publishes that record durably under the per-checkout flock before attempting
the edit, then releases the flock. A retry of the original create can make the recorded edit again; if the retry's shell
selects a different configuration, the shim keeps the existing record and skips the new edit. Later launches into the
same directory create no removal record.

Grok writes its own entry (R-7WKQ4), so the shim records the file and key Grok is expected to use before exec: the
trusted_folders.toml of the Grok home in the launch's environment, and the checkout's canonical path, which is the root
of its git repository. The record doesn't show that Grok wrote anything. A retry whose shell selects another Grok home
keeps the first record and can't stop Grok from writing the second file, so that entry stays. An older build that
rewrites the record drops the Grok field, and the entry stays then too.

enforced_by: test:crates/farhelm-supervisor/src/launch.rs::recovered_create_preserves_the_first_claude_trust_record,
test:crates/farhelm-supervisor/src/launch.rs::a_trusted_grok_checkout_records_what_archive_removes,
test:crates/farhelm-supervisor/src/agent_kind/grok/trust.rs::the_record_names_the_file_and_folder_grok_will_use

### R-BRTEW: Removal after Delete

Beyond R-TG45F and R-7WKQ4: the removal worker keeps directory admission for that path until the removal settles.
Terminal I/O and session listing use neither this guard nor the vendor lock.

Why: the path must not be reused while an old remover can still touch that path's key.

enforced_by:
test:crates/farhelm-supervisor/src/service/teardown.rs::claude_trust_cleanup_is_off_reply_path_and_fences_reuse,
test:crates/farhelm-supervisor/src/service/teardown.rs::deleting_a_checkout_removes_the_trust_grok_saved

### R-3JDHA: Checkouts that keep their trust

Beyond R-TG45F.

enforced_by: test:crates/farhelm-supervisor/src/service/teardown.rs::claude_trust_survives_a_refused_archive, review

### R-M0Y0W: Clearing the record

enforced_by: review

### R-BKYK1: Startup retries

A busy vendor lock is logged and leaves the record for a later startup, without any user-facing notice.

enforced_by:
test:crates/farhelm-supervisor/src/service/teardown.rs::claude_trust_startup_skips_busy_lock_and_recovers_later,
test:crates/farhelm-supervisor/src/service/teardown.rs::claude_trust_retired_record_recovers_at_startup

### R-SC1RK: Recovery may clear a replacement folder's trust

Recovery runs at startup or on a Delete retry, after successful pending-archive reconciliation.

enforced_by: review

### R-R1C0V: Claude's trust question

`ClaudeReader::trust_prompt` recognizes the captured trust question, its answer labels and the dialog footer. An
ordinary input box must not read as the trust question.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::claude_trust_prompt_matches_captured_dialogs_only

### R-PQ813: The other trust recognizers

- Codex uses its captured 0.159.0 folder-access menu (`waiting-trust`), the reported Quit variant
  (`waiting-derived-trust-quit`, derived from that capture), and the Back menu as a live drift run saw it on 0.175.0,
  whose footer adds `^c quit`. The Back choice requires `esc back`, optionally followed by `^c quit`, and Quit requires
  `esc quit`.
- Muse uses its 1.4.10-R6427.1, 1.4.14 and 1.5.1 startup trust menus. Only the workspace question with its trust and
  quit choices and current footer counts. An in-conversation wait gives no trust evidence.
- Grok Build uses its captured 2.0.31 startup question: the question, the warning, both choices with their keys and the
  version row that ends the screen. A narrow terminal clips the question and the warning, so a row may hold only the
  start of one. Which choice is selected shows only in color.
- Antigravity uses its captured 1.5.13 trust menu and its current confirmation footer. The model and effort may share
  the footer's row or, as a live drift run saw on 1.5.27, sit alone on an indented row below it. Accepted gap: any
  indented `<text> · <text>` row that is the last row below an otherwise intact trust menu, with only blank rows between
  them, keeps the menu recognized, so output shaped like that under a stale menu leaves the session listed as waiting on
  a trust question.

The read and draw paths apply to the recognized question in every directory.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::codex_trust_prompt_matches_captured_dialog_only,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::codex_trust_prompt_accepts_quit_only_with_its_current_footer,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::codex_trust_prompt_accepts_the_ctrl_c_hint,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::muse_trust_prompt_matches_captured_clipped_footers,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::antigravity_reads_only_the_current_trust_menu,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::antigravity_trust_menu_allows_its_status_on_a_row_of_its_own,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_trust_prompt_matches_only_the_current_startup_screen

### R-K29Q0: Anchored readings

Beyond R-9PXZ6: the anchors are the vendors' own wording and layout, preferring text shown to the user as an instruction
over decoration. Every dialog that asks the user something ends in a key-hint footer ("Esc to cancel", "enter to submit
answer", "enter continue").

Why: both agents redraw parts of their screen while idle (Claude's `/clear` hint, Codex's recap block and rate-limit
footer), and change counting reads every such redraw as work.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs::screen_fixtures_read_as_the_state_they_were_captured_in,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::unrecognized_claude_and_codex_screens_fall_back_to_change_counting

### R-SGKRV: Claude's working line

Notices can separate a timed spinner from the current box's top rule. Look up to six nonblank rows above it. After the
glyph, the spinner has a nonempty verb of one or more words, an ellipsis and a parenthesized timer beginning with an
ASCII digit, optionally preceded by the exact prefix `running Stop hook · `. Compaction
(`Compacting conversation… (1m 3s)`) counts too. Finished-turn prose without the ellipsis stays idle.

Claude can leave `Waiting for N background … to finish` in the transcript after a turn ends. Count that announcement as
work only on the last nonblank row before the current box's top rule. A listed task or footer hint alone stays idle.

Accepted gap: Claude draws notices such as its tip row between a timed spinner and the box. If it does the same below a
live wait, the session reads idle while background agents run, so the turn-finished sound can play early and Restart can
skip its working warning (R-4ANQM). No captured screen shows that layout.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::claude_working_line_is_recognized_by_shape,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::claude_background_wait_must_be_the_last_nonblank_line_above_the_box,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::claude_stop_hook_indicators_keep_the_composer_working,
test:crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs::claude_background_wait_screen_becomes_idle_after_the_turn_finishes,
test:crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs::screen_fixtures_read_as_the_state_they_were_captured_in

### R-WA0GF: Reply text shaped like a spinner line

For example `- Ran the suite… (2 failures)` just above the input box reads as working.

enforced_by: review

### R-H5DBS: Codex's terminal title

The title is the one the program last set, which the emulator keeps.

Why: Codex's on-screen `Working (…)` widget appears only during tool runs, never while prose streams.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::codex_title_decides_streaming_work_and_waiting_wins,
test:crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs::screen_fixtures_read_as_the_state_they_were_captured_in

### R-B2YZD: Precedence in the dedicated readers

Beyond R-9PXZ6: examples of a recognized screen with no state are a model picker and a transcript view.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::codex_title_decides_streaming_work_and_waiting_wins,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::claude_model_picker_is_recognized_by_either_footer,
test:crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs::screen_fixtures_read_as_the_state_they_were_captured_in,
review

### R-H5FRR: Muse's reader

Beyond R-WY0MX, the anchors come from the screens in R-JBW6Q. A ruled `❯` composer followed by its model/workspace
footer anchors idle. Immediately above it, `Working`, `Thinking` or `Calling tools` followed by `(… · esc to interrupt)`
anchors working. The timer begins with an ASCII digit. The animated glyph, provider, workspace and permission label are
not fixed.

The current workspace-trust menu (R-PQ813) and two dialogs captured on 1.5.1 anchor Waiting even while a tool shows as
running. Their position matters because the transcript and an unsent draft can repeat dialog text.

- A `Request user input` form shows a running timer and a selected numbered choice. Its final choice
  (`Tell Muse what to do instead`) and the select, move, note and interrupt key hints sit immediately above the
  composer. Word breaks between rows in that choice and the hints still count if the full wording survives.
- The shell confirmation replaces the composer. Its command question, allow and abort choices and `/permissions` hint
  occupy the last ruled box above the status footer.

The `Choose model` menu with its move, confirm and go-back footer anchors Unknown (R-B2YZD). Unrecognized screens use
generic change counting. Neither hook events nor the terminal title supplies Muse status.

Accepted gaps:

- The captures cover one question with choices and a single-stage shell command with the approval judge off. Free-text
  and multi-question forms, multi-stage commands, edit approvals and escalations from `:auto-review` are unverified. A
  question can read Idle if the header wraps or the choices or key hints are clipped.
- A transcript ending with the same running question and controls immediately above the composer can read Waiting.
  Conversely, a draft quoting the shell menu should stay idle. A submitted prompt just below a horizontal rule can look
  like the start of such a draft and hide a real shell approval.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::muse_working_indicator_must_sit_above_the_current_composer,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::muse_reader_recognizes_only_a_current_trust_question,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::muse_dialogs_take_precedence_over_work,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::muse_question_allows_wrapped_controls_but_requires_a_running_tool,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::muse_model_picker_preserves_status,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::muse_dialog_text_in_transcript_or_draft_is_not_waiting,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::muse_unrecognized_screens_keep_generic_history,
test:crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs::screen_fixtures_read_as_the_state_they_were_captured_in

### R-CYJAB: Grok Build's reader

Beyond R-R817Q, the anchors come from Grok Build 2.0.31 screens captured at 44, 60, 133 and 170 columns. At rest and at
work the boxed composer is the last thing above the key-hint footer. That is what tells a live question from a quoted
one: the transcript ends above the composer, and a draft stays inside its box.

- An approval or a question is a card, rows that start with `┃` at most two columns in, directly on the footer. The
  footer starts with a key hint (`2/4:select`, or `Tab:question` with the keyboard in the transcript) and has a `│`
  between its hints. An approval offers a `Yes` beside `No, reject`, or beside the `›` row that names the request. A
  question also needs `Waiting for answers:` in the status row above the card or in the title, since a form the user
  opened isn't a wait.
- A plan awaiting approval leaves the composer in place and ends its bottom border with `· plan approval`.
- Work is a Braille spinner at the start of the title, a status row ending in `[stop]` above the composer, or a running
  timer in the `Tasks` list there. The user can change the title, so it is not the only sign.
- From about 140 columns a session sidebar shares every row, and everything up to its divider is removed before any rule
  is applied. A session name can hold a bar too, so the divider is the terminal column where most rows have their first
  bar.

Why the title never proves a wait: in a terminal without focus Grok blinks `⚠ Action required` in front of the spinner
about twice a second, and the other half of the blink is an ordinary working title. Reading it would flip the session
between Waiting and Running. With no recognized card it only keeps the screen on change counting.

Accepted gaps: a full-screen view with no composer that ends in the text of a whole card, in the card's own place, would
read Waiting. An approval whose wording or layout changes reads by change counting until the rules follow.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_screen_rules_apply_only_to_grok_build_launches,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_cards_wait_through_every_title,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_action_required_title_alone_is_not_waiting,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_cards_above_or_inside_the_composer_are_not_waiting,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_card_with_output_below_it_is_not_waiting,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_question_form_needs_grok_to_say_it_waits_for_answers,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_work_is_read_from_the_title_or_the_rows_above_the_composer,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_work_rows_in_the_transcript_or_draft_are_not_work,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_sidebar_is_removed_whatever_the_session_names_hold,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_sidebar_survives_a_name_the_emulator_draws_narrower,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::grok_unrecognized_screens_keep_generic_history,
test:crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs::screen_fixtures_read_as_the_state_they_were_captured_in

### R-554ZY: Readers are held to real screens

For the capture procedure, see R-A47QM.

Some layouts have no capture of their own. Until a capture covers each one, its tests use a hand-made screen: a
`*-derived-*` fixture (`docs/agent-screen-fixtures.md`), or a screen written or assembled in a unit test. Four such
layouts were seen in live drift runs, and their screens are reconstructed from those runs. Claude Code 2.1.341 showed a
new model-picker footer (R-B2YZD) and a finished turn with the old background wait still above the reply and turn-end
line (R-SGKRV). Codex 0.175.0 showed a trust footer with `^c quit`, and Antigravity 1.5.27 showed model and effort on
their own row below the trust menu (both R-PQ813). Muse 1.5.1's `Calling tools` line was captured only above a shell
approval (R-H5FRR); its Working test places that captured line above the captured idle composer. Claude's
`running Stop hook · ` timer prefix (R-SGKRV), Claude's dialog footers broken across rows and Muse question controls
broken across rows (R-H5FRR) are tested only on hand-written or edited screens.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs::screen_fixtures_read_as_the_state_they_were_captured_in,
test:crates/farhelm-supervisor/src/agent_kind/screen_reader.rs::claude_footers_are_recognized_across_a_row_break

### R-A47QM: The screen fixtures

`scripts/capture-agent-screens.py` re-captures Claude Code and Codex screens as described in
`docs/agent-screen-fixtures.md`. Muse and Grok Build screens are captured by hand with `scripts/agent-tui.py`. Both run
the agent in a real terminal host with the environment a supervisor gives an agent and the supervisor's emulator
answering its queries. Versions captured before November 2026 come from a tmux pane and stay.

Why: agents in terminal hosts started before 0.36.0 still have the tmux environment that draws those screens.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs::screen_fixtures_read_the_same_from_the_emulator,
test:crates/farhelm-supervisor/src/agent_kind/screen_fixtures.rs::screen_fixtures_are_well_formed_and_cover_every_live_state

### R-JBW6Q: Muse's fixtures

enforced_by: review

### R-4RG51: Permission-footer fixtures

Why: these permission screens do not satisfy the activity-fixture contract.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/status_line_fixtures.rs::captured_permission_footers_match_and_ignore_transcript_mode_words

### R-XT70F: Claude's stored transcript

Beyond R-F3C0Y: Claude's hook reports a plain conversation ID, and admission alone may store more: the `transcript_path`
Claude sent with the same report, beside the ID, as a `claude:` locator (`LocatorVendor::Claude`, the `SessionLocator`
shape of Pi and OMP under its own reserved prefix). Keeping a path Claude reported is verification evidence, not
identification. `Stop` stores the bare ID, and later reports of the same ID keep it.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::a_finished_turn_keeps_claudes_capture_a_plain_id,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::a_claude_locator_resumes_its_id_and_stores_only_what_validates

### R-070EM: Why the transcript path is kept

Beyond R-T396D: a locator offers and fills exactly what the bare ID would.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::a_claude_locator_resumes_its_id_and_stores_only_what_validates

### R-Q3FKG: The path never costs capture

A report whose path is absent, not a string, relative, oversized or holding a control character stores the bare ID.

Why: the path only improves Restart.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::a_claude_locator_resumes_its_id_and_stores_only_what_validates

### R-JRR28: Which kinds store a transcript locator

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::muse_reporting_keeps_plain_ids_and_historical_launch_contracts,
review

### R-V4QDG: Reported and stored forms

A raw report is checked with `accepts_reported_conversation`; a stored value read back is checked with
`accepts_stored_conversation`.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::a_direct_agent_offers_resume_only_for_a_conversation_its_kind_accepts,
test:crates/farhelm-supervisor/src/service/core/tests/direct_agents.rs::a_direct_restart_resumes_no_conversation_its_kind_refuses,
review

### R-HW1VY: Claude's transcript is not a record

`locator_vendor` stays `None` for Claude, which keeps it out of the Pi and OMP pre-resume verification, and
`verifies_resume_target` stays false.

enforced_by: review

### R-MY1TD: Bare Claude captures

Beyond R-F3C0Y: only the supervisor's log notes that the stored value changed.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/claude_pin.rs::a_finished_turn_keeps_claudes_capture_a_plain_id,
test:crates/farhelm-supervisor/src/service/core/tests/claude_restart.rs::a_bare_id_from_an_older_build_resumes_unchecked,
review

### R-893NT: The Codex locator

Beyond R-WB6GW: process evidence is necessary but not sufficient.

Why: threads may share a process, so process evidence alone cannot identify the conversation.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/codex.rs::a_verified_codex_locator_resumes_its_persistent_thread_not_its_runtime_session

### R-B30XK: The Codex transcript's first record

The accepted sources are `cli`, `exec` or `vscode` (the source a Codex app-server stamps by default, whatever the
conversation's `originator`), rather than `mcp`, `unknown` or an object-valued subagent, internal or custom source.
Refusing `mcp` and `unknown` is R-WB6GW's accepted gap, not a finding that they are unsafe: the object-valued sources
are what mark Codex's internal and sub-agent threads. The record may be up to 1 MiB; other harnesses' first records are
held to 64 KiB.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/codex.rs::a_large_header_verifies_up_to_its_own_bound,
test:crates/farhelm-supervisor/src/agent_kind/records.rs::pi_and_omp_headers_stop_at_the_shared_bound,
test:crates/farhelm-supervisor/src/agent_kind/codex.rs::root_sources_including_app_server_parse_and_others_never_do,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_requires_root_session_metadata_in_one_payload,
test:crates/farhelm-supervisor/src/service/core.rs::codex_app_server_transcripts_are_admitted_and_pass_restarts_check

### R-YXH2N: The Grok locator

An updates-file locator names Grok's updates.jsonl. Distinguish a new format before verification. Keep earlier locators
readable and the event timestamp in canonical arbitrary-precision form.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/grok.rs::grok_reports_require_the_recorded_launch_format,
test:crates/farhelm-supervisor/src/agent_kind/grok.rs::unified_selection_survives_reload_and_a_late_stop,
test:crates/farhelm-supervisor/src/agent_kind/grok.rs::event_time_is_canonical_and_preserves_fractional_order, review

### R-YD5T9: Injection shapes

- Claude takes `SessionStart` and `Stop` entries in `--settings <json>`, each with a 60-second timeout.
- Terminal Codex takes `--dangerously-bypass-hook-trust --enable hooks`, after the independent `--no-daemon` argument
  (R-ZW5KV), and `hooks.SessionStart` and `hooks.Stop` entries, each with a 60-second timeout, in its per-launch profile
  (R-46AQ9). A legacy session's injection keeps
  `--dangerously-bypass-hook-trust -c features.hooks=true -c hooks.SessionStart=… -c hooks.Stop=…` (R-K84W7).
- Codex (Farhelm) gets no hooks or hook trust bypass.
- Muse takes `-c hooks=<JSON>` with Claude-shaped command arrays for `SessionStart` and `Stop`, each with a 60-second
  timeout.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::with_hook_argv_appends_each_integrated_kinds_own_flags,
test:crates/farhelm-supervisor/src/agent_kind/muse.rs::muse_hook_argv_roundtrips_json_and_shell_quoting,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_no_daemon_preserves_the_hook_decision,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::codex_hooked_profile_composes_every_section_into_one_document

### R-KRQ5X: Legacy sessions

Only a legacy session, from before launch kinds, still gets the previous release's injection, appended after its argv.
For these invocation shapes, injection is skipped with a logged reason rather than made to work, and the launch runs
with its original argv:

- for Claude, an argv that already carries `--settings` (Claude honors only the last one, so appending Farhelm's would
  silently discard the user's settings),
- an argv already steering Codex's own hook configuration (a second bypass flag risks a rejected command line, and the
  `hooks.`/`features.hooks` tables are the user's once they touch them),
- an argv already configuring Muse's `hooks` or `hooks.*` through `-c` (those settings belong to the user),
- for any of these vendors, an argv containing a bare `--` (the injected flags would become prompt text).

enforced_by:
test:crates/farhelm-supervisor/src/service/core.rs::with_hook_argv_yields_to_a_users_own_settings_flag_on_claude_only,
test:crates/farhelm-supervisor/src/service/core.rs::with_hook_argv_yields_to_an_invocation_that_already_configures_codex_hooks,
test:crates/farhelm-supervisor/src/service/core.rs::with_hook_argv_refuses_an_invocation_containing_a_bare_double_dash,
test:crates/farhelm-supervisor/src/agent_kind/muse.rs::muse_legacy_injection_preserves_user_hook_overrides

### R-TNYV2: The trust bypass is temporary

The explicit step tells the user what is being installed and has them accept specific hooks. This binds whoever adds
explicit hook installation.

enforced_by: review

### R-W4C4Z: Stop hooks do not announce

The announcement is `--announce`.

enforced_by: review

### R-QGPGP: The hooks switch

The switch is `FARHELM_AGENT_HOOKS` in the supervisor's environment. Unset, empty or `all` enables every reporter (the
default); `none` enables none; a comma list of kinds enables only the listed kinds (the list names kinds to keep, not
kinds to disable). It is read once at supervisor start and carried as a seam value.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/mod.rs::parse_agent_hooks_covers_the_documented_grammar,
test:crates/farhelm/tests/e2e/hook_identity.rs::hooks_can_be_disabled_by_kind,
test:crates/farhelm-supervisor/src/service/core.rs::a_startup_opt_out_reaches_the_launch_decision

### R-EDK1T: Installing the persistent hook files

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::persistent_hook_install_arms_the_launch_before_spawn,
review

### R-64K90: Outcome of hook-file setup

Beyond R-3S0KP: when the host's hook policy allows setup, an install error goes to the existing reporter setup
notification and the per-generation setup result. A disabled host policy records its reason without a notification.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::persistent_hook_install_failure_preserves_the_launch,
test:crates/farhelm-supervisor/src/service/core/tests/persistent_hooks.rs::persistent_hook_install_respects_consent_and_host_opt_out

### R-6PWJR: No scanning for Goose or Pi

Beyond R-4JAN2 and R-H4XZZ (identity comes only from the harness's report): Goose and Pi identify conversations only
from their reporters' reports; neither integration searches Goose's or Pi's own session stores to find or select a
conversation.

enforced_by: review

### R-EEHQN: Goose's reporter registration

Beyond R-4XC14 and R-A3KJQ: the current launch's controls are its enablement, executable and instruction controls. The
environment switches Goose's saved reporter on resume, R-Y307A's named exception to R-SRHNS.

Why: Goose persists the declaration in its conversation, so adding it again would duplicate it.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::goose_injection_is_exact_for_fresh_and_resumed_launches

### R-EAW2W: Pi's extension

Beyond R-A3KJQ. A file that already holds the expected bytes is used as it is. A power loss can leave the file empty or
as a shorter beginning of the expected bytes. Farhelm writes such a file again. Anything else at that path, a link
included, is refused. OMP's asset follows the same rule (R-YT575).

enforced_by: test:crates/farhelm-supervisor/src/pi_extension.rs::an_incomplete_artifact_is_written_again,
test:crates/farhelm-supervisor/src/pi_extension.rs::only_an_incomplete_artifact_is_written_again,
test:crates/farhelm-supervisor/src/pi_extension.rs::exact_artifact_is_private_and_reusable,
test:crates/farhelm-supervisor/src/pi_extension.rs::mismatched_existing_artifact_is_refused

### R-HDRT8: Pi's reports

The reports are serialized: one at a time, in order. Before Pi has persisted its session file, a report carries no file.

enforced_by: review

### R-SY25Z: The stored Pi locator

Listing and status never open the vendor's file.

enforced_by: review

### R-EXQ3H: Pi's resume check

Beyond R-ATR1C: Resume opens the exact file the locator names through the bounded no-follow regular-file reader and
compares the ID in its first `type=session` record with the locator's ID. When the check fails, the supervisor
compare-and-replaces that exact locator and generation with a same-ID locator that names no file. Because the
replacement is conditional, a concurrent newer report wins. A missing file notifies only if the replacement won. The
stale resume request is refused with a `Conflict`, never a silent fresh launch.

enforced_by: test:crates/farhelm-supervisor/src/store.rs::stale_report_replacement_preserves_a_newer_locator,
test:crates/farhelm-supervisor/src/service/core/tests/file_resume.rs::pi_and_omp_notify_only_when_withdrawing_a_missing_file,
test:crates/farhelm-supervisor/src/service/core/tests/file_resume.rs::pi_and_omp_keep_resume_on_read_errors, review

### R-GFACF: Capture passes reconcile hook reports

Leave conversations from other sources, such as a direct agent's protocol, alone. Reconciliation covers reports accepted
before the session entry was published and withdrawals made at restart time. The in-memory mirror is updated only if it
still holds the identity observed before the row read, so a different, newer mirrored identity is not overwritten.

enforced_by:
test:crates/farhelm-supervisor/src/service/core/tests/file_resume.rs::pi_report_before_publication_and_missing_file_refresh_the_offer,
review

### R-80J9M: A briefly stale offer

enforced_by: review

### R-9T27D: OMP is report-only

Beyond R-QXYF0: OMP is `AgentKind::Omp`, wire word `omp`.

enforced_by: review

### R-2RD14: Locators parse by the expected vendor

Beyond R-V8M7M: a locator under the wrong vendor's prefix is refused rather than accepted.

Why: accepting it would let one integration's report become another's resume target, a data-integrity bug.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::locator_round_trips_hostile_paths_and_controls_the_offer, review

### R-HN4DH: Plain-ID paths refuse every locator

Beyond R-HW0AW: those paths are restart offers, template substitution and report acceptance for ID-based kinds.

Why: a malformed locator must be refused as a locator, not fall through and be accepted as an ID.

enforced_by: test:crates/farhelm-supervisor/src/agent_kind/mod.rs::malformed_reserved_prefixes_reject_without_decoding,
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::a_direct_agent_offers_resume_only_for_a_conversation_its_kind_accepts

### R-ZQWWJ: OMP's header parser is its own

OMP's tolerance (for example of a leading title slot) does not loosen Pi's check.

Why: one vendor's tolerance must not become the other's loosening.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/mod.rs::omp_header_verification_accepts_only_the_session_shapes_it_parses,
review

### R-NRX8Z: OMP's classifier for legacy sessions

A legacy session is one launched before launch kinds. The classifier follows OMP's own command and flag-consumption
tables.

enforced_by:
test:crates/farhelm-supervisor/src/agent_kind/omp.rs::the_launch_classification_follows_the_effective_program, review

### R-QA4HN: OMP reports only from the interactive context

Beyond R-KZNCQ: the interactive context is `hasUI === true && mode === "tui"`, checked before identity, queueing or any
state. A child-shaped callback (a native task, a workpool, a revived child, or a context that throws) never touches
parent state. The queued closure re-checks a per-factory serial, advanced only on eligible parent events, as the
cancellation fence before the stale-ID and file reads and before creating a subprocess.

enforced_by: review

### R-R1FB5: A fileless OMP report withdraws the target

Why: gating the whole report on the file's existence would leave the previous conversation's resume target standing
after a fileless transition.

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::omp_proven_fileless_parent_withdraws_the_resume_offer

### R-YRVXA: OMP reports are serialized

enforced_by: test:crates/farhelm-supervisor/src/service/core.rs::omp_proven_transitions_report_in_order, review

### R-E6S7X: The public custom reporter

enforced_by: review

### R-EHGH1: Custom-agent admission

Beyond R-8FZZA.

enforced_by:
test:crates/farhelm-supervisor/src/procs.rs::custom_reporter_uses_only_its_documented_positional_trampoline,
test:crates/farhelm/tests/e2e/hook_identity.rs::custom_agent_positional_report_corrects_to_the_parent_and_restarts_it

### R-H04DG: Reporting off means no capture

enforced_by: review

### R-NT6TF: No missing-report timer for custom agents

enforced_by: review
