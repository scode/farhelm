# Home probe hangs for full 30s timeout and misreports TimedOut when app-server answers id 0 without a usable codexHome

Reviewed commit: 8b75450e0542233f3e2eccc0ea2461444dfa6e4b

## TLDR

When Codex's app server responds to Farhelm's configuration-folder query with an error or without a usable folder path
(for example on an incompatible Codex version or a rejected initialize request), the session launch hangs for 30 seconds
and reports a timeout instead of failing immediately with an accurate diagnosis.

## Details

Bucket: `other`. From the trailing review of
`ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`, Antigravity CLI `agy -p`, `gemini-4-neon` at high effort under
`persistent-review`). Source and contract analysis only.

### Home probe hangs for full 30s timeout and misreports TimedOut when app-server answers id 0 without a usable codexHome

Reviewer record `codex-profile-launch-compile/f1` (finding, log line 3); location:
`crates/farhelm-supervisor/src/launch.rs:1944`.

Reviewed commit: 8b75450e0542233f3e2eccc0ea2461444dfa6e4b Suggested bucket: other Confidence: confirmed proposed_drop:
none possible_cover: none TLDR: When Codex's app server responds to Farhelm's configuration-folder query with an error
or without a usable folder path (for example on an incompatible Codex version or a rejected initialize request), the
session launch hangs for 30 seconds and reports a timeout instead of failing immediately with an accurate diagnosis.
Details: In `crates/farhelm-supervisor/src/launch.rs:1904-1959` (`ask_profile_home` and `reported_home`),
`run_until_answered` (`crates/farhelm-supervisor/src/bounded_command.rs:265-350`) deliberately keeps the probe's stdin
open until the `answer` callback returns `Some(...)`, because `codex app-server --listen stdio://` stays alive reading
JSON-RPC requests from stdin until EOF. However, `reported_home` returns `Option<PathBuf>` and only returns `Some` when
a stdout line parses as JSON, matches `request_id` (`0`), and has an absolute non-NUL string at `home_pointer`
(`/result/codexHome`). If the app server actually replies to `id: 0` with a JSON-RPC error (`{"id":0,"error":...}`), a
`result` lacking `codexHome` (e.g., an older `codex app-server` prior to `codexHome` in `InitializeResponse`, while
`R-T7RS3` notes 0.172.0 is the minimum for `--profile` and `codexHome` was only verified on 0.177.4), or a
relative/empty `codexHome`, `reported_home` returns `None`. `read_until_answer` then keeps waiting for another stdout
line with stdin still open, while the app server waits forever for the next JSON-RPC message on stdin. Neither side
writes again, so every such launch deadlocks until `HOME_PROBE_DEADLINE` (30s, `launch.rs:1821`) and fails with
`HomeProbeFailure::TimedOut` ("it did not answer within 30 seconds") instead of immediately closing stdin and reporting
`HomeProbeFailure::NoAnswer`. The unit tests in `launch.rs:9774-9852` (`a_home_probe_without_a_usable_answer_says_why`)
did not catch this because every test stand-in exits immediately after printing its line rather than staying open on
stdin like `app-server`. How to verify: Run a stand-in script that reads one request line, prints
`{"id":0,"error":{"code":-32602,"message":"bad"}}` or `{"id":0,"result":{}}`, and then runs `cat > /dev/null` (mimicking
`app-server`'s stdin read loop); `ask_profile_home` blocks until `deadline` and returns
`Err(HomeProbeFailure::TimedOut)`. Fix: Have `reported_home` return a three-way result (e.g.,
`Option<Result<PathBuf, HomeProbeFailure>>`): if a JSON line has `response.get("id") == Some(id)` and
`response.get("method").is_none()` (i.e., a JSON-RPC response to our request, carrying `result` or `error`), immediately
return `Some(Ok(path))` when the pointer yields a valid absolute path and `Some(Err(HomeProbeFailure::NoAnswer))`
otherwise, so `run_until_answered` closes stdin and tears down the probe at once instead of waiting 30 seconds.

### Provenance

Trailing code review of `ed4d8a9e425a8ac22f1a643d9286606d8dddab8b..eb65f30ac97ace103892d916d4adaabb1ef9858b` (run
`16ae1f02-0598-42d8-b35f-9d7d4037c8cf`), Antigravity CLI `agy -p` (`gemini-4-neon` at high effort) under
`persistent-review`.

- `codex-profile-launch-compile/f1` (finding), group `codex-profile-launch-compile`, findings log line 3
