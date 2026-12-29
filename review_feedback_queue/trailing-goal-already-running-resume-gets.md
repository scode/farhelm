# A goal already running at resume gets a clock starting at the later resume reply

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

Elapsed work on a goal can appear shorter than it was, including after the supervisor reconnects.

## Details

Review codex-4/l5 at 0fcde06d911de46b735b07c786aebe2ddb8c9473 (adjacent resume caller of
88d4fd3346988017f7e2ef337539e8392c5fb834)

CONTRACT/direct-agents.md:463-485 (R-3WY57) measures from live start and omits missing times. In
crates/farhelm-supervisor/src/direct_agent/codex/, open.rs:134-161 keeps only thread and turn IDs when the start
precedes resume. open.rs:201-202 then synthesizes a start in the reply step. input.rs:765-770 uses that step's event
time. Check the automatic goal test with distinct observation times. Keep the original optional observation across
adoption and use unknown if unavailable.

Suggested bucket: other. Timing display only. Confidence: confirmed by source.

Possible coverage: adjacent resume group may cover.

### Related report from codex-11/f1

The timer omits work Codex already did while Farhelm was waiting for the conversation to open.

Review codex-11/f1 at 0fcde06d911de46b735b07c786aebe2ddb8c9473

Static source review at 6551db148. R-3WY57 measures elapsed work from the observed start. Under
crates/farhelm-supervisor/src/direct_agent/, runtime.rs:1347-1392 supplies per-line observation times. codex.rs:801-803
and codex/open.rs:134-168 discard the early turn’s timestamp, retaining only IDs. At open.rs:201-205 the synthetic start
uses the reply’s Effects, so codex/input.rs:770,532-558 dates the turn by that later line, including when the original
start came from undated replay. Check automatic_goal_before_resume_holds_the_launch_prompt with distinct observations
and an intervening adoption. Preserve the first observation with the pending turn and mark unknown starts uncertain.

Suggested bucket: other, incorrect elapsed time Confidence: confirmed

Possible coverage: codex-4 l5 is the same defect. Consolidate under #7000. The test at codex/open.rs:518 uses receive at
410-412 with time 10 for both observations, so the elapsed-time regression is invisible even though it checks prompt
deferral.
