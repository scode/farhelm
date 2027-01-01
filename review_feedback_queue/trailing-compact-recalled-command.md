# Recalling /compact saved before support arrived can offer compaction instead of sending literal text

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A draft set aside during startup can change meaning in history. Pressing Enter twice after recall can spend tokens
compacting the conversation without any edit to the first word.

## Details

Review report compact-3/l7 on ce7c5b574033db91dae78725839a75b042344618

All relative paths below are under crates/gui/farhelm-gui/src/. direct_agent/view.rs:7384-7389 only marks an exact typed
command when support is already present. Ctrl+C saves its original Typed kind via 6124-6131,7262-7266,2876-2878. Once
support arrives, Up restores that entry via 6978-6986 and 7130-7146. Only TypedCompact or a picked Compact becomes
Message. slash.rs:1246-1249,1712-1718 now interpret Typed against current support. view.rs:5622-5642 opens the menu and
a fresh Enter after presentation can run it. R-KYVNC requires recalled messages to stay literal until a first-word edit.
Inspect the same flow with support present at typing as a control. Normalize exact Typed /compact history entries too,
leaving active drafts and explicit agent picks distinct.

Suggested bucket: other, a second presented choice is still required. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
