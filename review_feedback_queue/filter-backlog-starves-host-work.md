# A backlog of filter changes prevents even ready host commands from making progress

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Changing filters repeatedly while the window catches up can stall unrelated actions, including one whose host has
already answered.

## Details

### Source from `transport/l13`

Change under review: 8275f63a2ea07b96ba166ce70199fa5948ae5ce2

Location: `crates/farhelm-helm/src/ui_channel.rs:1052`

crates/farhelm-helm/src/ui_channel.rs:864-890 creates lazy route futures. In the biased select at :1045-1098, receiving
another query wins over polling either lane, then awaits validation and a full reread of all collections
(:835-841,914-928,1122-1136). Each next queued query repeats this. For example, when an unordered command and several
filters are buffered together, the command is inserted but never polled until incoming traffic pauses. This contradicts
R-YYTPX (“those start on arrival”) and allows starvation even of an already ready reply.
crates/gui/farhelm-gui/src/session_list/filters.rs:267-281,344-365,407-440 sends every distinct choice without waiting.
crates/farhelm-helm-client/src/channel.rs:481-495 keeps the earlier command deadline running. Give both lanes a polling
opportunity between query flushes, preserving order within queries. ui_channel_tests.rs:3094-3158 holds Stop until the
queries finish so cannot catch this direction.

Suggested bucket: other, the delay depends on input backlog and projection speed. Confidence: confirmed scheduling
behavior from source. No claim that a normal burst exceeds the watchdog.

Possible cover: none

Proposed drop: none
