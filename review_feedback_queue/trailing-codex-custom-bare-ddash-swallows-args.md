# Codex Custom flags with a bare -- swallow {farhelm_args} (profile, effort, trust, hooks, endpoint, --no-daemon) and resume

Reviewed commit: 495a1be83d09fda1f8653e8d071d557360e1e50f

## TLDR

When a user's Custom permission flags for Codex include a bare `--` separator (which Farhelm explicitly accepts and
parses as an option delimiter), Farhelm places its own Codex launch flags (`--no-daemon`, `--profile` carrying reasoning
effort, workspace trust, hooks, and any custom API endpoint) and the `resume <conversation>` subcommand _after_ `--`.
Codex then treats Farhelm's flags and `resume` as positional prompt operands rather than options or a subcommand,
breaking launch/resume and silently losing effort, hooks, trust, custom API endpoint, and `--no-daemon`.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Codex Custom flags with a bare -- swallow {farhelm_args} (profile, effort, trust, hooks, endpoint, --no-daemon) and resume

Reviewer record `codex-profile-service-and-cutover/f1` (finding, log line 1); location:
`crates/farhelm-helm/src/launches.rs:626-645`.

Reviewed commit: 495a1be83d09fda1f8653e8d071d557360e1e50f (also interacts with 8b75450e0542233f3e2eccc0ea2461444dfa6e4b)
Suggested bucket: other (note: if `--` is the final Custom word and `{farhelm_args}` expands to `--no-daemon` alone,
Codex receives `--no-daemon` as prompt text and runs on the shared background server contrary to R-RA9ED; if Codex
accepted variadic positional words with a custom API endpoint configured, dropping `--profile` would also bypass the
custom endpoint, though multi-positional handling in Codex CLI was not verified and triggering requires user-authored
bare `--` in Custom permission flags contrary to R-RRFDG, so `highest` is not established) Confidence: confirmed
proposed_drop: none possible_cover: none TLDR: When a user's Custom permission flags for Codex include a bare `--`
separator (which Farhelm explicitly accepts and parses as an option delimiter), Farhelm places its own Codex launch
flags (`--no-daemon`, `--profile` carrying reasoning effort, workspace trust, hooks, and any custom API endpoint) and
the `resume <conversation>` subcommand _after_ `--`. Codex then treats Farhelm's flags and `resume` as positional prompt
operands rather than options or a subcommand, breaking launch/resume and silently losing effort, hooks, trust, custom
API endpoint, and `--no-daemon`. Details: At `eb65f30ac97ace103892d916d4adaabb1ef9858b`:

1. Commit `495a1be8` moved Codex's reasoning effort off `-c model_reasoning_effort=...` (previously inserted _before_
   Custom words at `crates/farhelm-helm/src/launches.rs:549-556`) into the per-session `--profile`, which is injected
   through `{farhelm_args}` at the _end_ of the command (`launches.rs:642, 645`). Workspace trust, hooks, custom API
   endpoint, and `--no-daemon` also ride in `{farhelm_args}`.
2. The same commit added `LaunchHarness::Codex` to `validate_custom_options` (`launches.rs:733-755`) using
   `.take_while(|word| word.as_str() != "--")` and updated `R-QTED7` (`CONTRACT/launch-agent-options.md:309-311`) and
   `R-EC7RJ` (`crates/farhelm-proto/src/launch/CONTRACT.md:117-120, 344-348`) to explicitly recognize bare `--` as an
   end-of-options delimiter in Codex Custom flags. The new unit test
   `codex_custom_flags_refuse_a_profile_option_before_the_delimiter` (`launches.rs:4222-4229`) explicitly compiles
   `-s read-only -- -p mine` and notes in a comment (lines 4226-4228) that where `{farhelm_args}` lands relative to `--`
   is an unresolved question.
3. However, `custom_positional_tail_len` (`launches.rs:1004-1027`) returns `0` for `LaunchHarness::Codex` (line 1015),
   only splitting `--` for `Antigravity` and `GrokBuild`. Furthermore, `compile` unconditionally pushes
   `FARHELM_ARGS_PLACEHOLDER` at the very end of `resume` and `argv` (`launches.rs:642, 645`) rather than before
   `positional_tail_len`.
4. Result: for a Codex Custom launch with flags `["-s", "read-only", "--", "-p", "mine"]`, `start` compiles to
   `["codex", "-s", "read-only", "--", "-p", "mine", "{farhelm_args}"]` and `resume` compiles to
   `["codex", "-s", "read-only", "--", "-p", "mine", "resume", "{conversation}", "{farhelm_args}"]`. At spawn
   (`crates/farhelm-supervisor/src/service/core.rs:16097-16108`), the shim still probes Codex and writes the per-session
   profile file, and expands `{farhelm_args}` to
   `--no-daemon [--dangerously-bypass-hook-trust --enable hooks] [--profile farhelm-<id>-<gen>]` _after_ `--`. Codex
   never parses those flags as options (and on Resume/Named Start never parses `resume` as a subcommand), instead
   treating them as positional prompt arguments (failing CLI parsing if multiple positionals are rejected, or sending
   `--no-daemon` as prompt text and falling back to the shared daemon if `--` was the last Custom word with no
   profile/hooks). Effort in particular is a direct regression from pre-`495a1be8`, where
   `-c model_reasoning_effort=...` preceded Custom words.
5. Neither `R-QTED7` nor `R-EC7RJ` accepts this as a known gap. How to verify: inspect `compile` (`launches.rs:549-652`)
   and `custom_positional_tail_len` (`launches.rs:1004-1027`), or assert the compiled `start`/`resume` argv in
   `codex_custom_flags_refuse_a_profile_option_before_the_delimiter` (`launches.rs:4222-4229`). Fix: either refuse a
   bare `--` in Codex Custom permission flags (consistent with `R-RRFDG`'s permission-flags-only contract and Codex's
   positional prompt model, updating `R-QTED7`/`R-EC7RJ`), or include `LaunchHarness::Codex` in
   `custom_positional_tail_len` AND insert `FARHELM_ARGS_PLACEHOLDER` before `positional_tail_len` (which would also
   keep `{farhelm_args}` ahead of `--` for Antigravity and Grok Build, while noting how `initial_prompt_arguments` at
   `core.rs:16113-16119` interacts with an existing `--`).

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `codex-profile-service-and-cutover/f1` (finding), group `codex-profile-service-and-cutover`, findings log line 1
