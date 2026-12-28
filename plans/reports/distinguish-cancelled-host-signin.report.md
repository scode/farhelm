### What this was about

If you pressed Update and then cancelled an SSH question, Farhelm could report that the update failed even though it
hadn't started. The same applied to Re-run and Uninstall. Cancelling now ends the wait quietly when Farhelm can tell SSH
stopped without connecting, before confirmation or the start of the change. You can try again immediately.

### Things you should know

Pressing Cancel alone isn't enough. If SSH exits on its own at the same time, if a setup connection might still exist,
or if the question expires, Farhelm still reports the problem. It also reports a cancellation after you confirm or the
change starts. An earlier warning stays visible and an available Update keeps its badge.

When a manual action shares an automatic check, cancelling ends the manual wait without a second failure message. The
automatic attempt still counts so the next background check won't immediately ask again. If a host address editor shares
that sign-in, the editor keeps the typed address and explains why the save stopped.

### Open questions and possible follow-ups

No decision needed. The feedback item about automatic updates stays open for the question's purpose, the warning after
cancellation and the message on expiry. Those concern automatic checks that no manual action joined. This plan
deliberately keeps their reporting and retry rules.

### PRs

- [#7070 End cancelled host sign-ins quietly before changes start](https://github.com/scode/farhelm/pull/7070/changes)

### Checks run, reused and skipped

- All 815 selected tests passed on the tree published as 3548ead9 (run 6d60c624-1b85-4561-9e33-ea61a0424735). SSH
  stand-ins exercised questions, browser checks, expiry and uncertainty. Provisioning, channel and window tests covered
  shared updates, address edits, the three actions with Hosts open and closed, reset and failure after confirmation. The
  recorder ran
  `env CARGO_BUILD_JOBS=1 python3 scripts/record-test-run.py --runner nextest --kind development --selection 'SSH relay, host planning and GUI, protocol' --concurrency '4 nextest slots; retries 0' -- cargo nextest run --locked -p farhelm-gui -p farhelm-helm -p farhelm-proto --lib -E 'test(ssh_setup_preflight) | test(sign_in) | test(provisioning::tests::new_address::) | test(hosts::) | test(ui_channel::tests::)'`.
  The filter excluded 9,743 tests. No selected test reported a runtime skip.
- A compile-only warmup at ab5bbac9 (no recorder ID) and run 2430a74a-721e-4990-93bb-f45bc4789b28 stopped with exit 143
  before any tests ran. The cause remains unknown. One invocation used a build option the recorder refused. The passing
  run used one compiler job.
- Rust formatting, Markdown formatting, diff checks, instructions, TODO and changelog checks passed. All 335 test delays
  had a rationale. The spec checker found zero errors and 371 warnings. The three mentioning touched paths concern
  process cleanup, older release history and an unrelated Linux TODO. None applies to the changed rules.
- No earlier runtime results reused. Skipped live host changes because the tests control the SSH process and can check
  the cancellation and failure cases without changing an installation.

### Review gate

Opus reviewed the PR at high effort. Added coverage for Add host, preserved the address editor's callback and corrected
the release note. Kept the deterministic check of competing SSH exit statuses because racing a real process could bypass
the cleanup decision under test. The spec review found that a competing signal could be missing from the local failure
details. Farhelm now keeps the observed exit status even if signalling the process group failed. Both reviewers of the
correction cleared it in delta review. The sessions retry rule could be mistaken for the setup rule. I left a note for
the next docs refresh because that is when the published guide is edited. No user-facing wording changed in the app, so
the wording review didn't apply.
