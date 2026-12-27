# Startup test checks close wiring by task completion, not at first window availability

Reviewed commit: 4807269dc35b24926d0978906709890a7981b099

## TLDR

The test cannot detect the gap it says it covers between the main window appearing and closing it being wired to quit.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `gpui-1/l12` at `crates/gui/farhelm-gui/src/bootstrap.rs:714`.

Correction to the runtime inference. vendor/gpui_platform_macos/src/window.rs:3676-3701 invokes a callback but
vendor/gpui/src/window.rs:2212-2230 separately schedules removal. A native close during handoff does not establish
removal before handoff. Withdraw the claim of a likely user-visible launch failure. The test gap stands.
vendor/gpui/src/app.rs:1733-1737,1795-1802,1833-1838 exposes the window before the outer task at
crates/gui/farhelm-gui/src/bootstrap.rs:239-259 installs the callback via :384-389. Lines 699-722 check only after that
task returns. Narrow the claim to handoff and separately test the outcome when an already registered window disappears
before handoff. If removed by then, handle.update fails and :497-501 treats it as a startup error.

Suggested bucket: other, test coverage.

Confidence: confirmed by source for the test only.

Possible cover: none

Proposed drop: none
