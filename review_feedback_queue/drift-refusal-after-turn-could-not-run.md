# Two drift checks report a vendor refusal after a successful turn as COULD NOT RUN

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

Two kinds of drift check can stop part-way after an agent update and be reported as a missing vendor login, although the
same check has just completed a logged-in turn. One of them is the check that a Codex session's shell commands stay
inside the session, where Stop and Delete can reach them, and that part needs no login at all. An all-harness run then
exits successfully.

## Details

Bucket: `other`. Harm is confined to opt-in maintainer test tooling. The outcome is visible but attributed to the wrong
cause.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-drift-1/l3`. Source and contract analysis only, unless the text says
otherwise.

Location: `crates/farhelm/tests/e2e/real_agent_capture/drift/base.rs:347`.

Codex base case: execute (`base.rs:25-35`) runs `base_session`, which returns Ok only after a real turn and a recalled
turn, and then `codex_command_tree_probe`. Its sessions use a private CODEX_HOME with a dummy key
(`prepare_private_codex_home` in `drift/mod.rs`) and are documented as needing no login (`docs/harness-drift-tests.md`:
'so these checks need no login and spend no turn'). Every classification point in the probes passes turned=false: both
Terminal::attach calls and `codex_probe_ready`, `run_in_codex_shell_mode` and `wait_for_chain`. refusal() in
`drift/mod.rs` then turns any `auth_block` marker, 'invalid api key', '401 unauthorized', 'not logged in' and 'select a
login method' among them, into DriftError::CouldNotRun. A Codex release that validates the key at startup, or stops
accepting this `auth.json`, would give 'vendor login or credentials needed'.

Capture timing: `capture_timing_hooks.rs` execute runs enabled, which completes a real turn, and then disabled, which
starts over with turned=false in attach, ready, `early_capture`, submit and `wait_for_disabled_reply` until its own
reply. If enabled passed and disabled hits a marker, the match in execute returns CouldNotRun for the case.

Why it is wrong: the DriftError doc in `drift/mod.rs` says 'Once a turn succeeds, a startup or resume refusal is a
failure', the doc of `run_in_codex_shell_mode` defines turned as 'whether this case already saw a successful turn', and
`docs/harness-drift-tests.md` limits the exception to refusals before the case's first successful turn. The same page
counts a login refusal in `credential_delivery` as a failure because that case needs no login.
`scripts/run-harness-drift.py:332` makes `could_not_run` nonzero only for an explicitly selected harness, and the docs
tell the triaging agent to report a missing prerequisite 'and nothing more'.

How to verify: read those call sites.

Fix: pass true in the Codex probes, and in the hooks-off half when the hooks-on half passed.

Reviewer's suggested bucket: other. Confined to maintainer test tooling; the outcome is visible but misattributed.

Confidence: confirmed for the classification from source; that a current Codex prints such a marker with the dummy key
was not observed.

Possible cover: none known.
