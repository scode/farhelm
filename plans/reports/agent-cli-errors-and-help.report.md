### What this was about

A prompt saved on Windows could fail before an agent saw it. Trying to start a second supervisor could produce a
read-only warning and a reference to an internal document. A timeout listing hosts, sessions, agents or templates could
leave the caller wondering whether it was safe to ask again.

### Things you should know

The CLI converts Windows and older Mac line endings to single newlines in `--prompt-file`, including standard input. The
raw file still has a 64 KiB limit, and its contents must be UTF-8. Approvals and retries use the same converted text.
Inline prompts keep their existing validation.

If another supervisor answers for the state directory, startup now stops before opening the store. The refusal names the
directory and points to the app to check the connection. A listing timeout now says nothing changed and gives retry
advice. Actions with possible side effects, including opening a URL or sending a notification, keep their uncertainty
warning.

The first handoff stopped because a question in another queued plan mentioned a rule still in draft. The landing monitor
directed a rebase after [the checker fix](https://github.com/scode/farhelm/pull/7373/changes). The normal check passed
without an exception or edits to that plan.

### Open questions and possible follow-ups

On Unix a prompt file can already have a name containing bytes that are invalid UTF-8. Farhelm opens that exact path
even though its general path rule calls for refusal. The file contents still have to be valid UTF-8. I recommend a
separate decision on whether to reject such names or allow local prompt sources as an exception. Rejecting them here
would break previously usable file paths in a change about line endings.

The three findings and the completed TODO are gone. The user experience effort has no unplanned or stale TODOs. These
fixes support keeping retry advice specific to the operation. I recommend continuing the existing queue and limiting new
planning here to the filename decision.

### The PRs

- [#7369](https://github.com/scode/farhelm/pull/7369/changes) accepts Windows and older Mac line endings in prompt
  files.
- [#7377](https://github.com/scode/farhelm/pull/7377/changes) explains duplicate supervisor startup and when a timed-out
  listing is safe to retry.

### Checks run, reused and skipped

The rebase onto d45b341e preserved both patches exactly. Main changed planning instructions, queue records and how the
spec checker handles queued questions. The stack removes a stale exception in a different part of that checker. No Rust
code, dependencies, wire versions or schemas changed on main.

- Reran `python3 -B scripts/spec-for check` (zero errors, 365 warnings) and `python3 -B scripts/test-spec-for.py` (245
  passed) to verify both changes together. Also checked formatting, whitespace, TODOs, changelog fragments, agent
  instructions and test delays.
- Reused recorded Rust tests from the original stack. At c6b3fe04 five prompt file and stdin tests passed
  (e5a5c933-7557-47f5-b784-d6db5837beac). An earlier invocation rejected the job limit before running any test.
- At 8e91b896 the 28 selected startup, ownership, connection and relay checks passed
  (1101fc4e-4b0c-438a-a9f7-72afbfdf9b11). Removing the early return in a temporary build reproduced the misleading
  warning and a schema error (66b6f241-4a74-4880-8c22-700cf0471f77). Five follow-up checks passed after tightening the
  path assertion at 8a995fda (7780bcb2-de9f-4416-9edf-d9eb303c75c1). Two affected timeout tests passed after final
  wording changes at 9592860e (c7db0706-d639-4f78-8848-b1ed3918e20e). The prior executor reported no runtime skips and
  only existing warnings from Clippy with `--all-targets --no-deps`. The handoff log records selections and run IDs,
  without the exact test filters.
- Skipped a repeat Rust build and broader suites because the rebase preserved all tested runtime code and fixtures. The
  independent checker changes were the only executable overlap.

### Review gate

Both drafts received separate Astra Medium reviews. The first passed cleanly. The second led to clearer comments and a
more precise assertion about the startup error. The single Gemini 4 Neon High review led to splitting the timeout advice
into three sentences. The wording survived the rebase unchanged.

The earlier independent spec review used an unpublished revision unavailable here. A fresh full review of
d45b341e..6e0e2b32 covered all three parts. It found no behavior or approval issues. I corrected two comments locally to
distinguish a lost connection from an expired reply budget and explain the separate check for supervisors sharing a
process. The only changes after that review were those comments.
