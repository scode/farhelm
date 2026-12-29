# Replacement created after a mute expired can sort as muted for its entire first burst

Reviewed commit: 90c2dd38e1ed7b12fc805cc2e3eb847406159a41

## TLDR

When the original disappears during a slow Replace, a new running session can stay among idle sessions even though its
mute ended before it started.

## Details

Review navigation-2/l8 at 90c2dd38e1ed7b12fc805cc2e3eb847406159a41

crates/farhelm-helm/src/sessions.rs:6210–6214 saves the original's active mute. If another Delete clears it before the
deadline and creation finishes after that deadline, store.rs:8397–8403 restores the saved row.
store/session_mutes.rs:292–301 copies a row with no unmute stamp regardless of deadline. sessions.rs:6513 wakes the
timer (session_mute.rs:77–91,107–133), which ends the stale mute against the replacement's current work start
(store/session_mutes.rs:183–195). Lines 75–80 hold the old frozen key until a later burst. aggregate.rs:271–273,322–334
sorts an unpinned running replacement with that hold among idle sessions. Further source check resolves the initial
stamp premise. crates/farhelm-supervisor/src/service/core.rs:13269–13294 seeds the creation-time key with status
Unknown. crates/farhelm-helm/src/sessions.rs:2472 caches it before copying. The first live Running listing
(crates/farhelm-supervisor/src/service/status.rs:504–512) need not advance the key because initial Running is not a
transition from known idle or waiting (CONTRACT/session-list.md:881–886). Skip restoring a timed mute whose deadline has
passed at copy time, without changing the normal unmute rules for an existing session.

Suggested bucket: other, uncommon sorting error. Confidence: confirmed for an ordinary newly created terminal session
with the creation-time key and no subsequent work transition. Static review only.

Possible coverage: R-GBQAC permits undoing a user unmute but requires only active mutes to transfer. R-RHKJX preserves
order until the next work start, which here was after expiry. R-VPW6S describes the hold.
