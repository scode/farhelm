# Deferred Codex replay can expose the checkpoint meter before processing retained output

Reviewed commit: fe59296025cdd02aea41d950d072f02d6588104d

## TLDR

After a supervisor update under heavy backlog, reconnecting can show an old percentage even when Codex has already sent
a newer reading or changed models.

## Details

Review codex-16/l4 at fe59296025cdd02aea41d950d072f02d6588104d

Under crates/farhelm-supervisor/src/direct_agent/, codex.rs:435-440,1500-1507 retains and serves saved context. R-AE47K
(CONTRACT.md:953-955) requires processing the retained tail before showing it. When outstanding writes leave
insufficient room for a step (runtime.rs:1153-1165,1300-1302, e.g. accumulated replies to requests,
codex/requests.rs:678-691), runtime.rs:6417 exits replay even before info.end, installs the core at 6467 and publishes
Connected at 6490,5835-5836. attach at 4853-4888 allows the otherwise settled session to return snapshot metadata at
3253-3260 while the unread update waits for draining and reread at 6562-6575. Trace a retained model change behind
deferred output in codex_context_follows_the_retained_tail. Withhold context in snapshots and live metadata until
adoption reaches the original end, then publish the current reading once. R-PS4ZX permits deferred processing and
continued attachment, but does not except the meter from the replay requirement. Synthesis evidence for reachability:
runtime/tests/codex.rs:1217-1231 already exercises retained Codex output exhausting step_room. It ends exactly at that
boundary. A further complete line instead hits runtime.rs:1300-1302. The new test at runtime/tests/codex.rs:1004-1073
inspects the core only after ordinary catch-up and never tests attachment during deferral.

Suggested bucket: other, an incorrect context display in a narrow ordering. Confidence: confirmed by source inspection
only.

Possible coverage: none
