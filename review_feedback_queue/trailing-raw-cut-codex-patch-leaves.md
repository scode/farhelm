# A raw cut in a Codex patch leaves the unfinished final path or web address clickable

Reviewed commit: 76da71620d6d10ad17972f6d9147e07764059ebd

## TLDR

Opening a shortened edit can offer a link to a different page or file because the end of the name was omitted.

## Details

Review chat-4/l7 at 76da71620d6d10ad17972f6d9147e07764059ebd (later integration of
f38295ce1befb79dfaaad90dd697c0592a1d7b67 and eb504f00028141d71daba9ffbada30c5f3361bb6)

Static cross-check of the assigned excerpt interface at range end.
crates/farhelm-supervisor/src/direct_agent/codex/projection.rs:730 and codex/projection/tools.rs:87,198 use
transcript.rs:244,705-712 which truncates patches at a character boundary without a marker. In
crates/gui/farhelm-gui/src/direct_agent/, transcript.rs:3074-3082,3151-3171 and view.rs:8378-8379 mark the line as an
excerpt. But links.rs:240-252,320-323 infers the end solely from the diff marker. For an ordinary raw cut it passes the
entire line, so crates/gui/farhelm-grid-model/src/paths.rs:255-279 treats its end as intact. A path or valid web address
still recognizable at the shortened end can resolve elsewhere. R-NFHM0 requires withholding possible continuations.
Carry a separate trailing-cut indication for the last unterminated patch line into recognition and check both terminal
and complete interior matches. The existing diff tests use explicit markers.

Suggested bucket: other, wrong link offered in a shortened preview. Confidence: confirmed by source.

Possible coverage: adjacent Codex patch integration, R-NFHM0
