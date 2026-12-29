# Later commit replaced eleven frozen format 14 checkpoint blobs and lost the original adoption checks

Reviewed commit: 9aa187205d56180c4874c5069033aee1b120e79d

## TLDR

Upgrade tests no longer check the original saved chats from the first format 14 writer. This is a test coverage loss,
with no demonstrated failure to reopen a session.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review approval-host/l5 at `crates/farhelm-supervisor/src/direct_agent/checkpoint/tests.rs:1471`.

Change 9aa187205d56180c4874c5069033aee1b120e79d (later change to dfd616578b8ccd5614240c7b007510058ea1bf9c fixtures).

crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:944-948 (R-AE47K) requires permanent original blobs. Compare git
diff --stat dfd616578 9fd219535 -- crates/farhelm-supervisor/tests/fixtures/direct-agent-checkpoint/v14 and git log on
the same directory. Eleven binary blobs changed in place including mid-turn.blob and permission-history.blob
(single-line binary records, line 1). checkpoint/tests.rs:1165-1167,1187-1205,1471-1498 compares against the replacement
files and views. The permission-history record formerly had runtime history without driver.live_modes. The new blob
includes both. runtime/tests.rs:13711-13713,13261-13275 now exercises only that replacement, so a reader that relied on
live_modes when restoring history could escape this check. checkpoint/tests.rs:2494-2521 removes live_modes only after
the positive round trip and never adopts that combination. Keep the original bytes in the adoption suite and use
separate fixture names for the new writer, with explicit expected-view adjustments.

Reviewer priority — other, loss of compatibility evidence only. Confidence: confirmed by source and repository history.

Possible overlap — agy/c3 concerns a different check. checkpoint/tests.rs:1471-1487 now compares frozen bodies directly,
but only against replacement files. acp/tests.rs:5543-5549 pins a present live_modes record. Neither restores the
original absent-field fixture. R-AE47K and checkpoint/tests.rs:1490-1495 explicitly require preserving existing blobs.
Retained after comparison.
