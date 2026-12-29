# Oversized Codex output loses the continuity marker on reattachment

Reviewed commit: 0fcde06d911de46b735b07c786aebe2ddb8c9473

## TLDR

After a message is too large to read, a returning viewer sees warnings but lacks the signal identifying where activity
became unreliable.

## Details

Review codex-11/l13 at 0fcde06d911de46b735b07c786aebe2ddb8c9473

Static source under crates/farhelm-supervisor/src/direct_agent/. runtime.rs:1319-1330,1555-1564 emits only Warning and
calls on_dropped. codex.rs:1276-1285 forwards to the newly recoverable gap path without the OutputGap normally supplied
by runtime.rs:1539. codex/input.rs:239-246 sends TurnUncertain live only, while codex/recovery.rs:426-430 adds an
ordinary Warning. transcript.rs:605 excludes TurnUncertain. R-ZE9PQ at CONTRACT.md:2614-2619 requires OutputLost even
for a dropped oversized possible answer. Compare this path with codex.rs:1087-1095 for malformed input and require a
retained OutputLost notice for an active turn. Viewer cross-check strengthens the fix. In
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1228-1256,2529-2541 only Gap or OutputLost right after a reply
marks its end Cut. An ordinary warning marks it Over. Replace the first size warning for Codex at runtime.rs:1321 with
OutputLost when appropriate, since appending it after that warning would still misclassify a clipped reply.

Suggested bucket: other, missing transcript signal. Confidence: confirmed from source, closing l13.

Possible coverage: codex-6 l6 concerns live text splicing across a journal gap, separate from an omitted marker.
