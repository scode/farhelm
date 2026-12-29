# Codex commands classified as reads or searches omit reported exit codes and lack the unknown-exit label

Reviewed commit: 76da71620d6d10ad17972f6d9147e07764059ebd

## TLDR

Codex commands classified as reads or searches omit reported exit codes and lack the unknown-exit label

## Details

Review codex-6/l4 at 76da71620d6d10ad17972f6d9147e07764059ebd

Extended after rechecking the absent-code case.
crates/farhelm-supervisor/src/direct_agent/codex/projection/tools.rs:35,88–94,109–122,254–261 uses Read/Search for a
single structured action but sends the command's optional code independently.
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1426–1436 counts nonzero as failure, yet 2960–2967,2983–2989
format both exit N and exit unknown only for Execute. A completed read command without a code looks like any other
completed read. CONTRACT/direct-agents.md:290 and crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:742–744 require
these diagnostics. Show any supplied code regardless of kind, and retain command provenance separately for absent codes
so ordinary read tools stay distinct. The GUI test at transcript.rs:8502–8516 uses only Execute. The supervisor test in
codex/projection/tests.rs:372–407 classifies a read but cancels it without a code.

Suggested bucket: other, missing diagnostic Confidence: confirmed by source

Possible coverage: none

### Related report from codex-7/l5

Opening a read or search command does not show its exit code, even when Codex supplied one.

Review codex-7/l5 at 76da71620d6d10ad17972f6d9147e07764059ebd

Resolved from source. crates/farhelm-supervisor/src/direct_agent/codex/projection/tools.rs:35,89-120,254-263 classify
commandExecution with one read/search/listFiles action as Read/Search while still emitting exit_code.
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1426-1435 uses the code for failure, but :2983-2989 prints it only
for Execute, violating R-F20D9 and the command classification at
crates/farhelm-supervisor/src/direct_agent/CONTRACT.md:2579-80. Compare a_command_exposes_its_observed_exit_code at
:8502, which only covers Execute, with these classified calls. Render any supplied code independently of tool kind.
Preserve separate refusal fold and failure-count logic at :2856 and transcript/work.rs:181.

Suggested bucket: other, incomplete diagnostics Confidence: confirmed by source

Possible coverage: codex-6 l4, consolidate with that record
