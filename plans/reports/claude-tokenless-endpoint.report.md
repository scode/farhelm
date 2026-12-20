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

### Landing

#### What else landed

This was the only plan in its round. Since the stack's base, main gained one code change: the Muse model catalog update
(#5776, plan `muse-model-catalog`), landed in the round before this one. Both changes edit the live agent test
instructions, the spec history and TODO.md, but in different sections. Both also touch the live agent test module: the
Muse change removed a Muse-only swap of a retired catalog model there, and this plan changed only the credential
delivery check, which never used it. The Muse change adds no database upgrade step, so this plan's upgrade step still
comes directly after main's latest one. The landing monitor and an independent reviewer each read both diffs against
each other and found no interaction. The rebase applied without conflicts, and the stack's diff after it is the one the
executor delivered, apart from surrounding context lines.

The landed change also closes a queued review finding that the database upgrade rules misdescribed two earlier upgrade
steps; that item is gone from the review feedback queue.

#### The landing's spec review

It ran, because main had gained the Muse change since the stack's base. A fresh spec review, split in two by topic, of
the rebased stack, which also checked what main gained, was clean. It confirmed that the two credential rule changes,
the placeholder token for tokenless endpoints and the new Claude rule saying the endpoint must ignore it, are the ones
you approved at planning and are recorded as your confirmations in the spec history. Its only notes were optional
wording suggestions.

#### Fixes the landing made

None. Nothing in the executor's report became untrue.

#### Checks

Checks run now, on the stack rebased onto the latest main, which is the tree that landed:
`python3 -B scripts/spec-for check` (0 errors), `cargo fmt -- --check` for the helm and the farhelm crate,
`dprint check` on the changed Markdown, `python3 releasing/check-changelog.py format`,
`python3 -B scripts/todo-picker.py check`, `python3 scripts/check-agents-md.py`,
`python -B scripts/check-test-sleeps.py` (no unexplained delays) and `git diff --check` on the stack's changes. All
passed. After the merge, the landing confirmed that main matches the tested tree apart from the queue's own files.

These ran on an arm64 Linux test machine against the same tree. All passed:

- `cargo clippy --all-targets -p farhelm-helm -p farhelm -- -D warnings`.
- The recorder run of `cargo nextest run --lib -p farhelm-helm` (run f38f6e7a-0dcf-42df-b2f4-3a45082cee72, 2,240 passed,
  no runtime skip messages). This includes the database upgrade test that resends launch settings only to hosts whose
  saved Claude choice is an endpoint without a token, the refresh tests on recipe and ordinary SSH hosts, and the
  placeholder test.
- The recorder run of `cargo nextest run -p farhelm --test e2e -E 'test(/real_agent_capture::drift::/)'` (run
  5448267a-fdc4-46d4-b9a8-bee4a3f04223, 110 passed, no runtime skip messages). These are the live agent tests' offline
  checks. They build the edited credential delivery check and the Muse change's edits in the same test module and run
  their offline tests. The edited request check itself runs only live, which the reused runs below cover; the live cases
  did not run here.

Reused: the executor's live credential delivery runs against a local server (Claude Code
9e9f6c39-aef0-4e9b-99b6-423e068df6cf, Codex 57925b21-fe8b-4d65-9ddf-a8009256efed). The rebase changed nothing in the
stack's diff, and what main gained does not touch credential delivery or either agent's launch, so they still apply.

Skipped: the rest of the end-to-end suite, GUI snapshot tests, and installer and live service tests. The change is
confined to the value the helm delivers for a tokenless Claude endpoint and its database upgrade step, both covered
above.
