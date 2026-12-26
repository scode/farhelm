## What this was about

Clear beside Test used to remove the saved Tensorlake API key immediately. Someone who had just pasted a replacement
could think Clear would only empty the field. Without a working key, Farhelm can lose access to running sandboxes that
may still cost money. You chose to ask first and start on Cancel.

## Things you should know

Both Credentials and Tensorlake now ask before removing the same saved key. Neither key appears in the question. Cancel
keeps the saved key and the draft. Confirming removes the saved key and empties the field on that page without saving
the pasted text. The other page keeps its own draft.

While the question is open, the other page cannot change the key. Resolve the question before trying to import a
configuration again. If the helm refuses to remove the key, the question stays open and your draft stays in place. You
can retry removal or cancel.

## Open questions and possible follow-ups

None.

## PRs

- [#6899](https://github.com/scode/farhelm/pull/6899/changes) asks before removing the saved Tensorlake API key.

## Checks run, reused and skipped

- The Linux test recorder ran `cargo nextest run --locked -p farhelm-gui --lib` for Tensorlake, Credentials, imports and
  closing Settings. All 196 selected tests passed on the final code in run `aa1b59db-689d-4f74-82a2-6a842add6a07`. They
  cover Cancel, a pasted replacement, a refused removal and retry, switching pages and closing during removal.
- In run `56b60e3a-0a54-4384-8bab-7fc54495f53c`, one new test mistook the normal catalog read on returning to
  Credentials for an unexpected request. The test now requires exactly that read. It passed alone in
  `2a792cf2-cb1f-4391-9a0a-4d62be4a41ef` and in the final selection.
- Rust formatting, `scripts/check-test-sleeps.py`, `scripts/check-agents-md.py`, `scripts/spec-for check` (386 warnings,
  no errors) and `git diff --check` passed. Reused `dprint check` and changelog format checks from `65ed933c` because
  the checked Markdown and fragment were unchanged. The archive link was checked separately.
- Skipped live Tensorlake calls and the full suite. The settings tests use a simulated helm to check the exact requests
  without removing a real key. The service itself did not change.

## Review gate

Opus High caught misleading import instructions, duplicate refusal messages and missing tests across pages. Those were
fixed. Gemini 4 Neon High suggested six wording changes, all applied and checked. Spec review deferred to landing
(#6855).
