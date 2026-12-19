## What this was about

When you sign in from a remote session, the CLI can ask Farhelm to open a link on your computer. A vendor change could
break that handoff or fix a known limitation without any change in Farhelm. The new opt-in Linux check runs both login
commands and records what reaches a test helm. It opens no browser, completes no login and spends no model turns. The
runner also drops an inherited `BROWSER` so a check run inside Farhelm cannot use the outer session's opener by
accident.

## Things you should know

Codex 0.179.0 forwarded exactly the link it printed. Claude Code 2.1.353 still sent nothing through Farhelm's command
template, but did invoke a single executable. As agreed, a future Claude that uses the template will fail the check so
we can revisit the limitation. This work leaves the shipped opener alone.

Claude printed a short manual link and gave the executable a different authorization URL with a localhost callback. The
first two Claude runs failed because the test expected named query fields in the manual link and then expected identical
links. An isolated comparison confirmed the difference. The test now checks both URL formats in the same session. It
cannot establish whether they carry the same OAuth state.

Avoid overlapping Codex logins. The test checks whether Codex's callback port is available, but another login could take
it between the check and startup.

## Open questions and possible follow-ups

An unrelated SSH sign-in spec summary omits that editing connection settings can restart attempts after a failed
sign-in. The detailed rule covers it. No decision needed. The checks stop at the helm request. Browser approval and
completing the sign-in remain outside their coverage.

## PRs

- [#5768](https://github.com/scode/farhelm/pull/5768/changes) checks remote browser forwarding in Codex and Claude Code.

## Checks run, reused and skipped

- `python3 -B scripts/test-run-harness-drift.py` passed all 34 runner tests (c3d3f716-73f9-4017-81b4-2d25abdb6f40).
- `cargo nextest run -p farhelm --test e2e -E 'test(/^real_agent_capture::drift::/)'` passed all 105 selected tests
  (aae3f6af-cf4b-4782-b1b6-ff4ff591f895).
- `python3 -B scripts/run-harness-drift.py --no-upgrade --category browser_opener` passed for Claude
  (ccf21022-bad1-4c13-9348-dc9b6da489fa) and Codex (e4c303f0-774b-4c42-8508-00917d580cac). Earlier Claude failures
  f6af3653-fc77-4a4d-986e-617a894e3f94 and 21c9b7f4-5d57-4330-869c-55e310f99b46 were test assumptions described above.
  The focused Claude rerun passed (f328170a-4163-4d62-a726-99f7c41dd83a).
- Reused the Rust and live results, e2e Clippy and delay check from 09adc40e. Only comments, a Python docstring and the
  spec dependency list changed afterwards. Rust formatting, diff checks, spec and agent instruction checks passed with
  advisory warnings on spec references and an archived heading. Markdown formatting passed for the guide, client
  contract and TODO. The two test inventories still have unrelated formatting differences in their existing Mac release
  test paragraphs.
- Skipped other agent categories, upgrades and the full workspace suite. The change tests installed login commands and
  exposes an existing client method without changing its behavior.

## Review gate

Opus 5.5 at high effort reviewed the change. The revisions cover Claude's distinct links, a clearer failure when Claude
uses the template and the Codex port check. The combined spec review found two missing client dependencies and three
comments that repeated rules. Reviewed, then verified via delta review. No user-facing text review was needed because no
in-app or end-user CLI wording changed.
