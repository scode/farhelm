# Claude’s first visible text can be cut to an excerpt when no preview exists

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A long answer received all at once can be shortened for both the live reader and anyone reopening the chat, even with
ample history space.

## Details

Review report adapter-2/l1 on 288c654926840e7d113f99730b0bad5c0d61d2aa

Paths relative to crates/farhelm-supervisor/src/direct_agent/ at e9b79ca5. Source confirms the lead.
claude-v1.mjs:12,700-716,740-763 permits a full assistant block within 1 MiB. claude/replies.rs:260-295 identifies a
fresh item or an opening with no visible preview, yet emits replace=true in both cases. Trace runtime.rs:3304-3325 into
transcript.rs:58,266-275,343-358,398. Above 128 KiB an initial answer gets one marked excerpt, instead of the split
appends possible for new text. There is no prior revision to replace atomically. Keep replacement for visible
corrections, emit new text as appends and track the first piece per item even when an envelope has multiple blocks.
Compare retained and live text against an equally sized streamed answer. Synthesis confirms the new-launch path too.
claude-v2.mjs:12,793-810,834-857 permits the same answer size.
https://code.claude.com/docs/en/agent-sdk/streaming-output#handle-a-stream-thats-cut-off identifies non-streaming
fallback as a supported path even with partial output enabled. transcript.rs:398-414 dispatches the oversized answer to
fit_text. The viewer at crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1158-1198 accepts a new item on its first
append. The proposed fix must preserve explicit replacement for a previously visible item that has since fallen out of
host history.

Suggested bucket: other, limited to long unstreamed blocks and a marked display cut.

Confidence: confirmed by source for the supported unmatched answer case. Frequency unknown.

Possible cover: R-PS4ZX mandates an excerpt for replacements but does not require treating a newly minted answer as a
replacement. R-ZE9PQ explicitly supports unmatched answers.

Proposed drop: none
