# History: crates/farhelm-supervisor/src/agent_kind

Read before changing or removing a cited rule; nothing here is a current rule.

## Decisions

- 2026-12-31 (R-TA0BV) Claude adapter version 2 adds summary reads and a distinct command. Version 1 keeps its original
  bytes and name so an existing host needs no upgrade.

- 2026-12-27 (R-B4ZCE) The maintainer accepted that with folder trust off, Codex (Farhelm) can save trust for a project
  with no saved choice. Forcing an untrusted override also suppressed project settings in already trusted folders.
  Source: the folder trust decision in the direct-agent-codex plan.
- 2026-12-08 (R-Y307A): the maintainer decided that `FARHELM_GOOSE_REPORTER_ENABLED` may switch Goose's saved reporter
  on resume, as a named exception for Goose and not a preferred mechanism, because a Goose resume takes no arguments,
  settling the open question between P0128.11 (integration is never switched through the environment) and I0855.10
  (Goose is the one kind the environment switches); source: maintainer decision 2026-12-08
- 2026-12-08 (R-B30XK): the maintainer accepted that the `mcp` and `unknown` Codex sources stay refused, as R-WB6GW's
  known limitation; they were not examined when `vscode` was admitted on 2026-11-26, and are not known to be unsafe;
  source: maintainer decision 2026-12-08

## Vendor observations

- 2027-01-01 (R-CYJAB, R-PQ813, R-R817Q) Grok Build 2.0.31, run with `--no-leader --permission-mode default` and a
  private `GROK_HOME` at 44, 60, 133 and 170 columns, showed `⚠ Action required - ` in its title for an approval but not
  for a question or a plan, and blinked those words on and off in a terminal that had lost focus. Escape moved the
  keyboard to the transcript and left the card open. In all eleven captured cards the footer started with a key hint two
  columns in. It asked about folder trust only once its home held a user hook. `/feedback` opened a framed box over the
  composer, not a card. Source: `scripts/agent-tui.py` captures in
  `crates/farhelm-supervisor/tests/fixtures/screens/grok/2.0.31/`.
- 2026-12-26 (R-KRQ5X, R-ESR6G) The live check for `claude-settings-flag-clash` ran Claude Code 2.1.358 with two
  `--settings` options in both orders. Only the last took effect. With Farhelm's settings last, `SessionStart` and
  `Stop` both fired and Claude read `secret.txt` despite the user's `permissions.deny` rule. With the user's settings
  last, Claude denied that read, read `public.txt` and ran neither hook. Both runs exited 0 without a duplicate flag
  warning or error.
- 2026-12-19 (R-H5FRR, R-JBW6Q, R-PQ813): in a fresh directory, `muse --model muse-ember-1.1` on Muse Code 1.5.1 showed
  the same trust choices and `Use Up/Down or 1/2, then Enter. Esc quits.` footer as 1.4.14. With
  `--trust-workspace --approval-mode untrusted --approval-judge off --disable-sandbox` added, Muse kept the composer
  below `Request user input` while the question was pending, replaced it with the command approval while showing
  `Calling tools`, and put `Choose model` below it for `/model`. The edit probe produced no approval prompt. Source:
  `scripts/agent-tui.py` captures in `crates/farhelm-supervisor/tests/fixtures/screens/muse/1.5.1/`.
- undated (R-7DXMB): the configuration-file precedence the Claude trust edit follows was observed for Claude 2.1.300;
  source: I0385.1
- undated (R-CYWCE): Claude 2.1.300 was observed to use `<selected-config-path>.lock` even when the selected
  configuration is a symlink; source: I0386.2
- undated (R-PQ813): the trust recognizers were pinned to captured menus of Codex 0.159.0, Muse 1.4.10-R6427.1 and
  1.4.14, and Antigravity 1.5.13; source: I0393.2
- undated (R-SGKRV): the `running Stop hook · ` prefix before Claude's timer was observed in Claude Code 2.1.310;
  source: I0434.8
- undated (R-H5FRR): Muse's dedicated reader was built from manually captured Muse 1.4.14 screens; source: I0434.16
- undated (R-ZW5KV, R-89EZQ): source evidence for the shared-server hazard, from OpenAI Codex `rust-v0.163.0` (commit
  `83086188`), as consequences of sharing execution rather than observations from a live daemon test:
  `codex-rs/app-server-daemon/README.md` documents the inherited environment and the lack of per-client environment
  isolation; `codex-rs/app-server-daemon/src/background_command.rs` preserves the starting environment (making
  process-scoped paths absolute); `codex-rs/app-server-daemon/src/backend/pid_start.rs` spawns the server with
  `setsid()` on Unix, which detaches its Unix session and process group but does not give each client a separate Farhelm
  ownership boundary; source: I0448.3
- undated (R-ZW5KV, R-89EZQ): why an explicit flag rather than relying on the hook flags, from Codex `rust-v0.163.0`:
  the hook flags already force embedded mode, but only as a side effect, because `codex-rs/tui/src/daemon_startup.rs`
  excludes both `--dangerously-bypass-hook-trust` and CLI configuration overrides outside a narrow allowlist that
  excludes `features.hooks` and `hooks.*`. With hooks off neither exclusion protects Farhelm, and a future Codex could
  widen the allowlist. `--no-daemon` is the explicit supported switch, declared in `codex-rs/tui/src/cli.rs`. The
  inspected version had no equivalent configuration key or environment variable: `features.daemon_auto_start=false`
  prevents starting a missing server but still attaches to an existing one
  (`codex-rs/tui/src/startup_orchestration.rs`), and auto-start defaults to true (`codex-rs/features/src/lib.rs`);
  source: I0448.4
- undated (R-ZW5KV): the explicit `--no-daemon` flag was observed to disable the auto-start path that builds the
  "Running without the shared background server" warning, so that warning disappears and the flag adds no line of its
  own (`codex-rs/tui/src/startup_orchestration.rs`, `codex-rs/tui/src/app/startup.rs`); the separate hook-trust warning
  remains when the hook's bypass is passed; source: I0448.5
- undated (R-ZW5KV, R-SDCTZ): source evidence for the command shapes that cannot take the flag, in the inspected Codex:
  `codex-rs/cli/src/main.rs` tests the flag before and after `resume` and `fork`; `codex-rs/exec/src/cli.rs` and its
  flattened `codex-rs/utils/cli/src/shared_options.rs` declare no such flag (exec already uses an in-process server,
  `codex-rs/exec/src/lib.rs`); the `--remote`, `codex agents` and `codex queue` refusals are in
  `codex-rs/cli/src/main.rs` and `codex-rs/tui/src/session_queue_commands.rs`, with rejection tests in
  `codex-rs/cli/tests/features.rs`; source: I0448.9
- undated (R-ZW5KV, R-0VWHZ): `--no-daemon` first shipped in stable Codex 0.156.0: `codex-rs/tui/src/cli.rs` has it at
  `rust-v0.156.0` (https://github.com/openai/codex/blob/rust-v0.156.0/codex-rs/tui/src/cli.rs) and not at
  `rust-v0.155.1`; source: I0448.11

## Retired designs

- undated (R-K29Q0, R-H5DBS): the earlier Codex-only masking of its composer out of change comparison is gone: wherever
  it applied, the Codex reader now recognizes the composer and answers from content, so the comparison no longer decides
  anything there; source: I0434.15
- undated (R-9T27D, R-DHX8N): OMP's selector stripping and its end-of-options refusal were removed together with resume
  derivation in protocol 39, when the helm began composing the resume command from launch choices; source: I0452.9

## Protocol changes

- undated (R-9T27D): protocol 22 introduced the OMP agent kind, protocol 23 added `LaunchHarness::Omp`, and protocol 24
  also carries the owned-checkout vocabulary; source: I0452.16
- undated (R-A2G8C): protocol 84 made the stored workspace-trust choice active for Claude launches, so a supervisor
  needs to apply the settings edit in its launch shim; source: I0819.1
