# Restarting an old Codex session that sets hooks as one table still adds Farhelm's hooks

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

A Codex session made before the launch-kinds upgrade can carry the user's own hooks in its command. If they are written
as one table (`-c hooks={...}`), Farhelm does not notice and adds its own start and stop hooks on Restart. The user's
hooks for that session can then silently stop running.

## Details

Bucket: `other`. Only sessions from before launch kinds that use this spelling are affected, and what may be lost is a
hook for that launch, not data.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer records `sup-agent-kind-2/f1`, `sup-core-8/l2`. Source and contract analysis only, unless
the text says otherwise.

Coverage check when recorded: Possible cover for triage: FILTER.md, "Upgrades from older releases combined with another
rare condition". It needs a legacy session, and the unusual spelling may count as the other rare condition, but that is
not one of the kinds the filter lists. R-K84W7 keeps legacy injection as it was without accepting this gap, and R-KRQ5X
states the opposite.

Location: `crates/farhelm-supervisor/src/agent_kind/codex.rs:311`.

steers_hook_tables (codex.rs:310-312) matches only values starting with 'hooks.' or 'features.hooks'. The inline-table
spelling '-c hooks={SessionStart=[...]}' (also with --config, and joined) starts with 'hooks=' and is missed, so
inject_hooks proceeds and appends -c hooks.SessionStart=... and -c hooks.Stop=... after it. '-c=hooks.SessionStart=...'
is missed too, because stripping '-c' leaves '=hooks.'; whether Codex accepts that spelling is unverified. R-KRQ5X
(agent_kind/INTERNALS.md:647) says injection is skipped for 'an argv already steering Codex's own hook configuration
(... the hooks./features.hooks tables are the user's once they touch them)'. Its Muse bullet names both 'hooks' and
'hooks.*', and the Muse predicate matches both; the Codex one does not.

Verify by reading both predicates; fix by also matching 'hooks=' and adding it to the refusal test.

Route: only legacy sessions reach inject_hooks (R-KRQ5X), at their next restart or resume.

Suggested bucket: other; narrow population, no data loss. Confidence: likely; the predicate gap is confirmed from
source, the unverified premise is how Codex merges a later dotted -c key with an earlier inline table.

possible_cover: R-KRQ5X describes the intended behavior and does not accept this.

A second reviewer adds:

- The Muse check that does match is at `crates/farhelm-supervisor/src/agent_kind/muse.rs:76`.
- The test `with_hook_argv_yields_to_an_invocation_that_already_configures_codex_hooks`
  (`crates/farhelm-supervisor/src/service/core.rs:35450`) says 'in every spelling that steering comes in' but lists only
  dotted keys, so it cannot catch this. Add `['-c', 'hooks={SessionStart=[]}']` to its list to verify.
- Route: `FarhelmArgsMode::of` (`core.rs:3227-3233`) sends `SessionLaunch::Legacy` to `legacy_hook_injection`, R-XAK2B
  keeps typed and profile sessions legacy, and `restart_compatibility_refusal`
  (`crates/farhelm-proto/src/session_launch.rs:463-473`) does not refuse Codex. It needs a stored resume command that
  carries the option and a captured conversation.
