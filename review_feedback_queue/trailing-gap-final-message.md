# Gap recovery loses a complete final message when stdout closes without a newline

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

After an output gap, a complete final response can disappear if the agent closes output without a newline.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `clear/l27`, log line 84, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:217-227,242-262,555-577,622-633`

TLDR: After a gap in output the last complete response can go missing if the agent closes its output without adding a
line break.

At f677bd92fbe8e8a2e05117c293808c31e9ce5f61 runtime.rs:620-644 sets skipping on both streams even if only stderr was
lost. :230-241 tests a whole JSON object on newline, and :263-265 retains a bounded suffix. But :271-275 always rejects
the saved last line when skipping, and :695-697 never forwards it. Without the gap the implementation treats EOF as the
end of that same message.

R-2G0T3 direct_agent/CONTRACT.md:375-377 requires reading a whole first message. R-BWGME:543-548 includes a clear still
waiting when the gap preceded handoff. This can lose a final transcript update or fail to learn a new ID if such a final
reply ends the stream. Tests runtime/tests.rs:1777-1805 terminate both answers with a newline. Apply the same object
check at EOF for stdout after an uncertain gap, separately from l7's known overlength discard.

Bucket other for parser inconsistency.

Confidence confirmed source only for the skipped object. acp.rs:1-2 describes newline-delimited JSON, so a vendor
sending this ending and any wrong-resume consequence are unestablished. Potentially highest only if a real supplied
agent ends an opening reply this way and thus causes wrong-conversation resume.

possible_cover none explicitly accepting the difference at EOF. proposed_drop false.
