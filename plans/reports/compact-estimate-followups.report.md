# Context estimates after Compact

### What this was about

After updating Codex from 0.180.0 to 0.180.1, the context meter could disappear after `/compact`. Farhelm accepted
estimates from exactly one version. The maintainer chose to accept versions from 0.180.0 on and to check Claude’s
Compact action against the actual SDK before and after Clear.

### Things you should know

Codex still has to give one unambiguous reading for the right conversation, turn and model. A 0.180.0 prerelease falls
below the cutoff. A 0.181.0 prerelease qualifies. On resume, the version that created the conversation can't vouch for
the Codex running now. Saved checkpoints keep their existing format. An older or unverified version can still use
Compact if otherwise supported. Without a qualifying reading, or if you stop compaction, the meter stays blank until a
fresh report arrives.

The Claude test used the pinned SDK 0.3.354 and CLI 2.1.354 with a local provider and no paid turns. Compact worked both
times. Farhelm got estimates of 15,616 and 15,458 tokens out of 400,000 without another model call. Each next prompt
carried the right summary in the same conversation. After Restart only the post-Clear conversation came back. The test
checks the data sent to the pane. It doesn't draw the meter or test billing.

### Open questions and possible follow-ups

I recommend stopping here on compaction. The pinned Claude versions worked without an adapter change. The separate
Near-term item covers when to run this opt-in test. For the broader direct agent effort, the test illustrates why model
history and visible history are separate. Claude used the summary while Farhelm kept the original reply. When
conversation history resumes, plan just the first milestone, keeping early messages by shortening older tool output
first. Retention and privacy choices still affect the later work.

### PRs

- [#7590](https://github.com/scode/farhelm/pull/7590/changes) keeps the context estimate across Codex updates.
- [#7591](https://github.com/scode/farhelm/pull/7591/changes) exercises Claude Compact on both sides of Clear.

### Checks run, reused and skipped

- The recorder ran
  `cargo nextest run --locked -p farhelm-supervisor -E 'test(codex::tests::compact::) | test(direct_agent::checkpoint::)'`
  to check eligibility, event ordering and saved formats.
- The Codex compaction and checkpoint suites passed all 108 selected tests on Linux x86-64
  (`96f65395-5f9f-4a12-8daa-43bb9529668a`, then `5303e533-e8b9-41bc-b887-2e9861c2c69d` after tightening the version
  test). The second run at `23a54e39` matches #7590 byte for byte. The Claude test changes leave those paths untouched.
- `python3 -B scripts/claude-host-proof/run.py --driver` passed in rootless Podman
  (`d5731d25-20b4-46b6-b049-be6b576eade4`, then `7aaf631b-7a31-469d-97d8-16cbfdf891b5` with the stronger assertion). The
  final run at `9bde7862` matches #7591 byte for byte. Neither suite reported runtime skips.
- Deno type checking, Rust and Markdown formatting, test delay, changelog, instruction, TODO and spec checks passed. The
  fixture has no standalone Deno tests. The driver run exercised it.
- Skipped the full suite and desktop tests because the change affects only Codex version eligibility and the Claude
  fixture. Live account tests were outside scope.

### Review gate

Opus reviewed both PRs at high effort. The first review led to a stronger check that older versions retain Compact and
clearer changelog wording. The second led to checking for a nonzero estimate, printing recent events on failure and
clarifying the Clear helper. The whole-stack spec review was clean at `4ffce5a6`. Skipped wording review because no
in-app text changed.
