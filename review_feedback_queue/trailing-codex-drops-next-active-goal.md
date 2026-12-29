# Codex drops the next active goal’s usage while a previous steer reply is pending

Reviewed commit: fe59296025cdd02aea41d950d072f02d6588104d

## TLDR

The meter can keep showing the previous turn’s percentage after Codex has reported a newer one and gone idle.

## Details

Review codex-16/l3 at fe59296025cdd02aea41d950d072f02d6588104d

Under crates/farhelm-supervisor/src/direct_agent/, codex/input.rs:193-203,737-752 identify the live successor after
completion while a steer reply is outstanding. Take a confirmed root with unchanged known model, no gap or switch.
codex.rs:865-870 requires the predecessor ID and an unfinished predecessor (codex/input.rs:220-222), so even a valid
matching successor update is ignored. Its completion is saved at input.rs:807-811. On steer settlement
input.rs:659-662,854-869 publishes both boundaries, and codex/settings.rs:522-530,780-782 keeps the previous reading.
R-GB1W8 and R-3VV6W require the latest active-root reading. No buffering for later confirmation is needed in this case.
Use the live turn identity and check its effective model, accepting immediately when unambiguous. Check
codex/tests/switch.rs:983-1009 with usage before the reply and no subsequent update. The existing test supplies usage
only after publication.

Suggested bucket: other, an incorrect context display in a narrow ordering. Confidence: confirmed by source inspection
only.

Possible coverage: none
