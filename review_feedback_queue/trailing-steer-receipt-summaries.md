# Steering and recovery summaries omit when to show a message and hold a completed turn

Reviewed commit: e2c74cb5a8012de460df0bde3741bde9638853b7

## TLDR

A reader following the product summary could still show a message as delivered when Codex has only accepted it and can
still discard it.

## Details

CONTRACT/harness-codex.md:130-133 describes the target of Enter and Queue but omits the display condition added at
284-285 and has no pointer to the waiting case. The old successful-reply echo satisfies that summary even when the turn
is interrupted before pickup, the concrete case in crates/farhelm-supervisor/src/direct_agent/codex/tests.rs:1382
onward. Under Checks beyond the verdicts, add the wait-until-added condition and point to R-P2FZ3 in the summary. Keep
the detail and summary consistent. Extended after checking the matching recovery exception.
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:724-726 calls for history repair but omits the exception at
1810-1811 to ordinary end-of-turn loss settlement at 3753-3755. A supervisor following the summary can declare an
accepted steer uncertain immediately on completion while the scan is still finding its receipt. See codex/tests.rs:2906.
State the hold and its item, merge or successor boundaries in R-2G0T3's summary as well.

Suggested bucket: other, specification maintenance only. Confidence: confirmed by source

Possible cover: R-ACCKR and R-P2FZ3 govern implementations, but do not make this rule's summary conservative on its own

Introduced in 4cf12ae12ee356bcf7c638589ddc54613fe2abc1.

Trailing review codex/f1.
