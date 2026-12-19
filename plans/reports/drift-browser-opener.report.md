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

### Landing

#### What else landed

This was the only plan in its round. Since the PR's base, main gained muse-waiting-status-detection (#5760, #5763),
which teaches Farhelm to recognize Muse Code's question and shell approval prompts and moves the Muse drift tests to the
Ember model; a TODO entry recording a decision to revisit about a Claude drift check (#5765); and queue bookkeeping. The
Muse change edits the same drift test module and drift test guide as this plan, in separate places. The rebase applied
without conflicts and left this plan's changes exactly as the executor delivered them.

The landing's independent review of this PR against what main gained found no interaction. The new browser checks use
only the Codex and Claude Code test setups and shared helpers that the Muse change left alone, and the drift test guide
reads coherently with both changes. It also noted that the runner now dropping an inherited `BROWSER` setting helps the
other drift categories too: before, an agent in a drift check run from inside a Farhelm session could inherit the outer
session's opener.

One optional improvement, not made at landing: the check that Codex's fixed sign-in callback port is free can report
"could not run" for about a minute after a real Codex sign-in on the same machine, because the probe does not allow
reusing a port that was just closed. Codex itself would start fine then. Allowing port reuse in the probe would remove
that false alarm without weakening it.

#### The landing's spec review

The spec review ran, because main had gained code since the PR's base, and found nothing to fix. The checks confirm the
existing rules on opening links from remote sessions rather than changing them: Codex 0.179.0 hands Farhelm exactly the
link it prints on screen, and Claude Code 2.1.353 still runs only a single program name, not the command Farhelm gives
it, so its sign-in links still do not reach Farhelm (the known limitation). Nothing main gained touches a rule this plan
relies on.

The reviewer noted optional items:

- The Claude Code rule on browser opening (R-C9DAM) still names 2.1.296 as the version observed; 2.1.353 behaves the
  same. Naming the new Claude check as that rule's enforcing test would also tie the two together.
- The drift guide's sentence that even an empty `BROWSER` overrides Farhelm's opener could cite its rule (R-PN7QM).

Neither was made at landing; both are wording only.

#### Fixes the landing made

None.

Nothing in the executor's report became untrue.

#### Checks

Checks run now, on the PR rebased onto the latest main, which is the tree that landed:
`python3 -B scripts/spec-for check` (0 errors), `cargo fmt -p farhelm -p farhelm-helm -- --check`, `dprint check` on the
changed guide, client contract and TODO list, `python3 -B scripts/todo-picker.py check`,
`python3 scripts/check-agents-md.py`, `python -B scripts/check-test-sleeps.py` (no unexplained delays),
`python3 -B scripts/test-run-harness-drift.py` (34 passed) and `git diff --check` on the PR's changes. All passed.
`dprint check` still reports formatting differences in `.agents/validation.md` and `.agents/run-all-tests.md`, the lists
of checks the PR edits, but main's copies already have the same differences and the PR adds none. After the merge, the
landing confirmed that main matches the tested tree apart from the queue's own files.

These ran on an arm64 Linux test machine against the rebased PR. Both passed:

- `cargo clippy --all-targets -- -D warnings`.
- The recorder run of `cargo nextest run -p farhelm --test e2e -E 'test(/^real_agent_capture::drift::/)'` (run
  2bada745-99b9-4805-abcc-dd96d4ed6563, 106 passed, no runtime skips). This covers the non-ignored drift tests, now
  including the one Muse test main gained.

Reused: the executor's live runs of `python3 -B scripts/run-harness-drift.py --no-upgrade --category browser_opener` for
Claude Code (ccf21022-bad1-4c13-9348-dc9b6da489fa, with its focused rerun f328170a-4163-4d62-a726-99f7c41dd83a) and
Codex (e4c303f0-774b-4c42-8508-00917d580cac). The rebase left the PR's changes identical, and nothing main gained
touches the browser checks, so they still describe the code that landed.

Skipped: other live drift categories and agent upgrades, which spend vendor turns and need a separate opt-in, and the
full workspace suite, since the PR adds opt-in tests, makes one existing helm client method public without changing it,
and updates the drift runner and documentation.
