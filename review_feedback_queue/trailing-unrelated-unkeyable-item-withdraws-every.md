# An unrelated unkeyable item withdraws every waiting decision without answering Codex

Reviewed commit: 4202cc9c28b46500c00eb1f7758f80980186f53e

## TLDR

Questions and approvals can disappear while Codex still waits, leaving the user unable to answer even after
reconnecting.

## Details

Review codex-9/l2 at 4202cc9c28b46500c00eb1f7758f80980186f53e

In crates/farhelm-supervisor/src/direct_agent/codex/requests.rs:131-147,440-451 any item start or completion with a
missing or over-128-byte ID on a live turn takes the global gap path. Lines 527-544 do warn (correcting the initial
lead) but drop all threads’ callbacks without replies. codex.rs:810-825,1144-1148 continues normally and may release
prompts, skipping the recovery at 1238-1273. R-2G0T3 scopes item withdrawals to the item and requires declining
unverifiable changes. Preserve unrelated waits and decline affected edits, or enter full recovery for actual lost
output. Check with an independent child wait beside an unkeyable root item.

Suggested bucket: other, uncommon compatibility failure can require stopping a turn. Confidence: confirmed by source for
invalid or oversized item IDs. Frequency unknown.

Possible coverage: none
