## What this was about

Claude Code asked for `/login` on a clean host when a recipe or SSH host specified a custom API endpoint without a
token. It never sent the prompt, even to a local server that needed no authentication. This was the outstanding failure
from the credential delivery checks.

## Things you should know

As agreed during planning, Farhelm supplies a fixed public placeholder when no token is selected. The endpoint must
ignore `Authorization: Bearer farhelm-tokenless`. For a gateway that rejects the header or needs custom headers, choose
**None** for Claude credentials and configure Claude Code directly. Named tokens still work. Codex still omits the
header when no token is selected.

Existing hosts refresh the launch settings on reconnect using the then-current selection. Running Claude Code sessions
keep their original settings until restarted.

## Open questions and possible follow-ups

No open decisions. The next docs refresh can use `website/docs-notes.d/claude-tokenless.md` and the updated
`website/CONTRACT.md` mapping for the SSH and sandbox guides.

## PRs

- [#5777](https://github.com/scode/farhelm/pull/5777/changes) lets Claude Code send prompts to tokenless API endpoints
  and refreshes existing hosts.

## Checks run, reused and skipped

- Ran `scripts/run-harness-drift.py --no-upgrade --category credential_delivery --harness claude --harness codex`
  against a local server. Claude Code 2.1.353 sent both Messages requests, first with the synthetic token and then with
  the placeholder (run `9e9f6c39-aef0-4e9b-99b6-423e068df6cf`). Codex 0.179.0 sent both Responses requests, first with
  the synthetic token and then without authorization (run `57925b21-fe8b-4d65-9ddf-a8009256efed`). No request carried an
  API key. The server deliberately returned 401, so this proves delivery through the first request only.
- Recorded `cargo nextest run -p farhelm-helm -p farhelm` with the credential delivery, endpoint, recent migration,
  fresh database and non-ignored drift tests selected. All 189 passed (run `bcdb6fcc-bd70-4513-aa1c-4c6540f721e0`),
  including one refresh on both host types and preservation of unrelated credentials.
- Ran Clippy on both affected packages with all targets and warnings denied, Rust formatting, the test delay checker,
  changelog format, instruction links and spec checks. All passed with no new warnings.
- `dprint check` passed on changed Markdown. The repository-wide check reported four unchanged files at the plan base,
  `.agents/run-all-tests.md`, `.agents/validation.md`, `releasing/mac-vm-test/TRIAL.md` and
  `TRIAGE_OUTCOMES_ARCHIVE.md`.
- No earlier plan's evidence reused. The runtime checks still apply after comment, spec and bookkeeping edits. Skipped
  unrelated suites because the change is confined to endpoint delivery and its upgrade path.

## Review gate

Opus 5.5 at high effort found no code defects. Addressed its documentation and routing feedback. Both independent spec
review shards completed. Reviewed, then corrected locally to clarify that reconnect uses the current choice and to
correct two older migration descriptions. The spec checker found no new routing obligations. Skipped the in-app wording
review because no user-visible application text changed.
