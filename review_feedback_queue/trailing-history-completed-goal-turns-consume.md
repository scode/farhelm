# History-only completed goal turns consume recovery budget again after the next output gap

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

A later small gap can end an otherwise recoverable chat because Farhelm fetches turns it already repaired.

## Details

Review codex-11/l5 at 0fcde06d911de46b735b07c786aebe2ddb8c9473

Static source review at 6551db148. Under crates/farhelm-supervisor/src/direct_agent/, codex/recovery.rs:416-428 starts
an idle scan after last_completed_turn. If a goal ran and finished entirely during the gap after known turn A, the scan
can see completed B and idle metadata. Lines 483-512 and 563-577 project B but call turn_completed only for the active
ID. With no active turn, codex/input.rs:806 never records B. After fresh settings and a second gap before any live
completion, A is still the boundary. B’s items again count toward the 128-item and byte limits, so two individually
admissible batches can cause failure. R-AE47K and R-2G0T3 require keeping and stopping at the last known completion.
Advance the anchor on reconciliation to the newest completed header unless live traffic advanced it further. Check two
successive scans with an idle goal completion in each.

Suggested bucket: other, unnecessary failure requires repeated loss and autonomous work Confidence: confirmed

Possible coverage: none
