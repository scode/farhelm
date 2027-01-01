# The adapter forwards old-session prompts and Clear after seeing a conversation reset

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

After Claude switches conversations, Farhelm can still forward a prompt or Clear meant for the old chat. Whether the SDK
acts on it in the new chat is unknown.

## Details

Review report adapter-1/l4 on 7191f1fa465ff2eb5de95cab42bba9443b5492ae

Under crates/farhelm-supervisor/src/direct_agent/, claude/clear.rs:112-116 binds Clear to the old session. Lines 208-213
withdraw unsent work only once Rust observes the reset. claude-v2.mjs:899-905 already knows the session changed and
cancels callbacks. At 1029-1056 only Compact checks the target. Clear checks availability alone, and send goes straight
to the same Query before fresh setup can be confirmed (R-3CZP5). claude-v1.mjs:771-777,886-899 likewise forwards these.
Inspect independent journal and command paths with a previous-session command still in transit. Check session at
handoff, report a stale command as refused and preserve the prompt for recall. Respect versioned assets.

Suggested bucket: high for stale handoff. Confidence: confirmed handoff in source. Actual use in the new conversation
depends on SDK handling of a mismatched session_id, which the local contract does not establish. No established loss of
user work.

Possible cover: R-BWGME marks already handed prompts uncertain but doesn't require forwarding them after a known switch.

Proposed drop: none.
