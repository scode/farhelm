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

### Landing

This was the only plan in this landing. While it was being built, main gained only the plan for the next step of keeping
a session when its agent is replaced ([#7592](https://github.com/scode/farhelm/pull/7592/changes)), with its notes and
TODO entry. None of that touches Compact or the context meter, and nothing conflicted.

I had the whole plan reviewed again after the rebase. One fresh reviewer checked it against the specs and another looked
for conflicts with main. I also read the full change myself. We found no bug and no conflict.

Both reviewers noticed that the spec disagreed with itself. The detailed rule now says that the estimate needs Codex
0.180.0 or later, but the summary above it still didn't mention a version. An earlier review had already queued that as
a finding. Its example said that Codex 0.181.0 must show no estimate, which your decision reversed. I added the version
to the summary and removed the finding from the queue ([#7590](https://github.com/scode/farhelm/pull/7590/changes)). I
also listed the Claude test under the rule it now checks ([#7591](https://github.com/scode/farhelm/pull/7591/changes)).
These are text fixes that follow from what you approved, so I checked them myself without another review.

One small effect the report doesn't mention: a chat already running on Codex 0.180.1 or later when Farhelm moves to this
version still gets no estimate after Compact. Farhelm judged the version when that Codex started. The meter stays blank
until the next reply brings an ordinary reading, as it does today. After Clear or Restart the estimates work. I left it
alone because the meter is blank rather than wrong, it happens only once, and only builds from main that already had
Compact are affected. No release or release candidate has it yet.

Checks for the landing:

- Formatting, whitespace, changelog, TODO, test delay, instruction and spec checks pass on the final version. The spec
  check gives the same 378 warnings as before. The type check of the Claude test's local provider passes too. I ran it
  before the text fixes, which don't touch that file.
- I reused the report's test runs, the 108 Codex compaction and checkpoint tests and the offline Claude test. The code
  they ran is the same as in the delivered PRs, the rebase left the plan's changes exactly as delivered, and main gained
  no code. My own fixes changed only spec and queue text.
- I ran no further tests for the same reason.
