# An upgraded request can show Allow with no visible indication that every choice cancels

Reviewed commit: c233f41b798ba59e51a46f1d50d295ec1f12b281

## TLDR

After an update, a pending permission request with only allowing choices can look like an ordinary approval even though
clicking one cancels it. The explanation can be gone before the user first sees it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `streams-2/l6` at `crates/farhelm-supervisor/src/direct_agent/acp.rs:5834-5844`.

Source analysis at a0074f6bf. crates/farhelm-supervisor/src/direct_agent/acp.rs:5834-5844,6208-6216 puts the explanation
in an ordinary warning once for each old request, with no request identifier or title. At 6268-6296 a request with no
rejecting option keeps all the original labels and kinds. The snapshot carries no indication of forced cancellation.
runtime.rs:837-842,1947-1949,4623-4635 emits the warning before replaying the journal tail. transcript.rs:1285-1371
keeps a bounded suffix, so later output from the same turn can displace the warning while the request survives. Even
when retained, simultaneous warnings refer to “this request” without saying which.
crates/gui/farhelm-gui/src/direct_agent/view.rs:8516-8527,8592-8618,8664 renders from the pending request.
acp.rs:5470-5497 actually cancels. Verify by tracing a formats 3–8 pending request with no refusal through adoption and
sufficient later transcript output before attach. Keep the one-time warning, but identify cancellation on the affected
ask itself, e.g. through a request-specific state displayed beside the choices, accounting for protocol compatibility
and bounds. This extends an older title-only fallback to ordinary format 3–8 saves. Revision after tracing publication
and click handling: supervisor direct_agent/runtime.rs:4635-4688 consumes the tail privately and drops fresh events
at 4679. There is no separate live delivery to rescue a displaced warning. direct_agent/transcript.rs:1316-1373 reserves
no space for it in the ready snapshot, whereas R-ZE9PQ preserves the pending request. GUI direct_agent/view.rs:8680-8706
shows the option label and “Send this answer to the agent”. Supervisor direct_agent/acp.rs:5485-5497,6168-6177 sends
cancellation and warns again only after the user acts. GUI direct_agent/transcript.rs:1363 treats that resolution as
withdrawn. Synthesis comparison: distinct from streams-1 l2 (live request admitted before resume confirms the
conversation, acp.rs:4042) and l5 (oversized choices leave a running action stale at acp.rs:4103). Neither requires
adopting a pending request. Here the saved request is stripped and cannot approve. Streams-1 l6/l7 concern the clear
delivery boundary at runtime.rs:1084,1136. Shared replay code does not make those the same failure.

Suggested bucket: other. A misleading control and a cancelled request, with no demonstrated loss of user work.

Confidence: confirmed from source for this input shape, frequency unknown. No execution.

Possible cover: R-2G0T3 requires listing all options and cancelling with a warning when none refuses. It does not
explicitly accept losing the explanation before presentation. R-PS4ZX bounds history.

Proposed drop: none.
