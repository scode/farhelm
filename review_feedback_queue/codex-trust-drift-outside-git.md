# The live check of Codex folder trust may run where Codex never asks

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

The check that Codex accepts Farhelm's 'trust this folder' choice may run in a folder Codex would never ask about. If
so, it would still pass if Codex stopped honoring that choice in real projects.

## Details

Bucket: `other`. A possible coverage gap in an opt-in test.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `e2e-drift-3/f2`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: `FILTER.md`, "Harm whose route is not established in shipped code", was considered. It
does not clearly match, because `screen_status.rs:192-194` states the premise as fact ("Codex asks only about a git
repository"), while other evidence in the repository conflicts with it.

Location: `crates/farhelm/tests/e2e/real_agent_capture/drift/workspace_trust.rs:41`.

`check_launch`(Codex, trusted = true) uses the fixture's work directory, a plain temporary directory (`drift/mod.rs`
`with_drift_fixture`), and requires the composer to open with no trust question. `screen_status.rs:192-194` says 'Codex
asks only about a git repository, so it gets a new one inside it' and runs `git_init` for its own untrusted launch; the
base probes run `git_init` too. If that comment holds, reaching the composer in `workspace_trust` is no evidence that
trust was honored. `docs/harness-drift-tests.md:195` says 'a trusted launch has to reach the composer on its own'. What
remains is `check_codex_trust_profile`, which shows only that Farhelm wrote the trusted entry, and the untrusted launch,
which shows that Codex reads a projects entry from the same profile. A change that affects only the trusted value, or
only repositories, would not be noticed. `screen_status`'s trusted Codex session and `declared_command`'s trust marker
also run in the plain directory.

Checks done: read every `git_init` caller in the drift suite (`base.rs:345`, `screen_status.rs:198`); searched
`CONTRACT/harness-codex.md`, `agent_kind/INTERNALS.md` and docs for when Codex asks, and found no rule. The evidence
conflicts: `scripts/capture-agent-screens.py` runs Codex in a plain mkdtemp directory with no git init and handles its
trust question there, and the 0.159.0 waiting-trust fixture exists; `workspace_trust.rs:201-203` also says a generic
question can appear in a fresh directory.

Missing premise: whether the installed Codex (0.175.0 or later) asks in a non-repository directory when no trust entry
exists. Starting it once in an empty directory with a private CODEX_HOME and no trust choice settles it. Fix if it does
not ask: run the trusted Codex launch in a `git_init` directory, as `screen_status` does. If it does ask, the
`screen_status` comment is wrong and this finding falls away.

Reviewer's suggested bucket: other. A coverage gap in an opt-in test.

Confidence: likely, on the premise above.

Possible cover: none.
