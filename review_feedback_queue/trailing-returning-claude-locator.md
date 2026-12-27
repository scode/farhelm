# Restart adopts a returning Claude locator but skips the missing-file decision

Reviewed commit: dcf196a7c478c897bf6e8693040099d2698f20ef

## TLDR

Likely, based on source inspection. If Claude switches away and back while Restart waits, Farhelm can try to resume by
ID when the final saved state calls for a fresh start and a notice. Claude may resume or report an error.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `resume-2/l3` at `crates/farhelm-supervisor/src/service/core.rs:14104`.

Synthesis narrows the consequence. A returning conversation need not be unsaved. The observable difference is command
selection and notification, not established work loss. In crates/farhelm-supervisor/src/service/core.rs:13880-13906 a
bare A prepares no fallback. Input remains possible during settlement at :13993-14008. Two accepted SessionStarts B then
A with usable paths yield a locator for A at service/core/vendor/positional.rs:230-243. This is the second sequence in
service/core/tests/claude_restart.rs:744-766, except the switch and return occur after the first snapshot. With A's file
invisible (e.g. remapped home), agent_kind/mod.rs:2812-2816 accepts decoded ID equality and service/core.rs:14098-14110
adopts that locator, but and_then cannot add the missing fallback. Lines 14120-14135 resume and :14305-14310 supply that
new locator to store.rs:5266-5270, so the comparison succeeds. R-8G7M0 requires using the new form for the check and
R-KFY26 forgets the finished turn after switching. Check the two reports at the existing late-report seam. Either fence
the reverse transition as an intervening selection or prepare the fallback before stopping and use the final locator.

Suggested bucket: other, narrow timing window, retry available.

Confidence: likely. Source confirms the branch and the contract supports leaving and returning. Two separate reports
being admitted inside the window is unobserved. The real Claude rotation case at
crates/farhelm/tests/e2e/real_agent_capture/drift/conversation_rotation.rs:207-220 covers only /clear.

Possible cover: R-BPTZ2 concerns the previous conversation. Here both switches are already durable and the issue is how
to launch the current one.

Proposed drop: none
