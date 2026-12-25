# Grok Build drift tests wrap launches in GROK_HOME and bypass Farhelm's grok --version gate

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a

## TLDR

Test gap: every Grok Build 2.x real-agent drift test compiles with a `GROK_HOME` wrapper prefix, which disables
Farhelm's pre-launch and pre-restart `grok --version` gate (`R-XQKAZ`), so a Grok version-output change that breaks real
user launches still passes the entire drift suite.

## Details

Bucket: `other`. From the trailing review of
`f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Every Grok Build drift test wraps the launch in GROK_HOME, silently bypassing Farhelm's real grok --version gate (R-XQKAZ)

Reviewer record `grok-tests/f1` (finding, log line 2); location:
`crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs:1634`.

Reviewed commit: 65877eaec99edf83a8de31c8ac5019985cb8293a Suggested bucket: other Confidence: confirmed Proposed drop:
none Possible cover: none TLDR: The real-agent drift suite for Grok Build 2.x never actually exercises Farhelm's Grok
2.x version check against the installed `grok` CLI. If a future Grok release changes `grok --version` in a way Farhelm
rejects (such as printing a second line, writing to stderr, or taking more than 5 seconds), all Grok drift tests still
pass while ordinary user launches of Grok Build 2.x fail. Details: Under R-XQKAZ
(`crates/farhelm-supervisor/src/launch.rs:1507-1511`, `requires_grok_build`), Farhelm runs its pre-launch and
pre-restart `grok --version` check only when
`selection.harness.requires_unified_version_check() && selection.wrapper_prefix.is_none()`. That gate feeds
`crates/farhelm-supervisor/src/service/core.rs:15627` (`shim_grok_version_ok`) and
`crates/farhelm-supervisor/src/service/core/host_launch.rs:428-444` (`check_grok_restart_version`), both of which parse
stdout with `is_grok_build_2` (`crates/farhelm-supervisor/src/launch.rs:1520-1541`).

However, in `crates/farhelm/tests/e2e/real_agent_capture/drift/mod.rs:1620-1648` (`with_drift_supervisor_using`), every
Grok Build drift case has `kind.offers_persistent_hooks() == true`, so `PrivateConfig::prepare` always sets
`seams.grok_home = Some(mirror.private)`. Lines 1634-1647 then unconditionally put `["env", "GROK_HOME=..."]` into
`selection.wrapper_prefix`, compiling a wrapped `SessionLaunch::Agent`. As a result, `requires_grok_build` evaluates to
`false` in all eight Grok Build drift cases (`base`, `capture_timing_hooks`, `conversation_rotation`, `initial_prompt`,
`named_conversation`, `permission_modes`, `persistent_hooks`, `subagent_rejection`), so neither `shim_grok_version_ok`
nor `check_grok_restart_version` ever runs against the real installed `grok` binary.

The runner's `REQUIRED_VERSIONS` check in `scripts/run-harness-drift.py:28-30,324-328` does not cover this gap:
`scripts/harness_upgrades.py:104-120` runs `grok --version` with a 60s timeout, merges `stderr` into `stdout`
(`stderr=subprocess.STDOUT`), and checks only the first non-empty line, whereas `launch.rs:1520-1557` enforces a 5s
timeout, reads `stdout` only, and rejects any multi-line stdout (`line.contains(['\r', '\n'])`). Thus a Grok release
whose `--version` adds a second stdout line (e.g. a notice) or writes to stderr would pass `run-harness-drift.py` and
all eight Rust drift cases while breaking every unwrapped Grok Build 2.x launch and Restart for real users.

How to verify: Trace `with_drift_supervisor_using` (`drift/mod.rs:1620-1648`) -> `compile_agent_launch` ->
`requires_grok_build` (`launch.rs:1507-1511`). What a fix looks like: Exercise Farhelm's real supervisor version check
(`check_grok_restart_version` and/or an unwrapped Grok Build check) against the installed `grok` binary in the `base`
drift case (for example, as a `CommandProbe` or dedicated pre-check in `drift/base.rs`), or propagate `GROK_HOME` via a
supervisor test seam without setting `selection.wrapper_prefix` when the test does not need a wrapper.

### Provenance

Trailing code review of `f677bd92fbe8e8a2e05117c293808c31e9ce5f61..fca597bcf592c2bdb32b49cc7ac4c7c090312381` (run
`77f58fd5-a0cb-4808-9be0-ed27e884dd68`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `grok-tests/f1` (finding), group `grok-tests`, findings log line 2
