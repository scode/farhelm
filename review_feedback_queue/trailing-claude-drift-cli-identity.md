# Claude drift can attribute a passing case to a different installed CLI version

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

With two Claude installations, a maintainer can upgrade one version and receive a passing verdict for it while both
launches used the other.

## Details

Review report launch-4/l10 on 8527a2781a05e0e8258fa0dd3812f9b3b3b75ce6

Revision adds the governing drift procedure at docs/harness-drift-tests.md:379-386. scripts/run-harness-drift.py:325-338
promises the version each case ran against. scripts/harness_upgrades.py:60-67,112-128,364-382 records the runner PATH's
claude. crates/farhelm/tests/e2e/real_agent_capture/drift/claude_direct.rs:225-253 checks that environment too. Follow a
login profile that puts another supported installation first through
crates/farhelm-supervisor/src/direct_agent/probe.rs:19-36 and claude-v2.mjs:281-296,946-951. Farhelm uses that resolved
executable. The case at claude_direct.rs:42-56 ignores incoming catalog versions (claude-v2.mjs:1016) and never compares
either run with the reported one. scripts/test-run-harness-drift.py:843-867,889-895 mocks both cases, checking shared
preparation only. Compare the two live version reports with the prepared release or report the tested versions
separately. This route requires no auto-update.

Suggested bucket: other, inaccurate maintainer evidence.

Confidence: confirmed by source for different runner and login PATHs, no runtime observation.

Possible cover: none

Proposed drop: none
