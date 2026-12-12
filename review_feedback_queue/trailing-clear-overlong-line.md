# The runtime can process part of a message it told the user it ignored

Reviewed commit: 5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f

## TLDR

The runtime can process the tail of an agent message it says it ignored.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `clear/l7`, log line 19, reviewed `5d78ce0a6053a5e9f9f6abd0e709742dcfd4f32f`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime.rs:182-193,211-251,489-505`

TLDR: The runtime can process part of a message it told the user it ignored. The gap salvage path also runs after
hitting the length limit across stdout chunks. Once partial is cleared and skipping becomes true, a subsequent suffix
that parses as a JSON object is accepted on newline. Leading JSON whitespace makes the no-proper-suffix assumption false
even for valid protocol lines. The effect depends on read boundaries. A warning claims the overlong line was ignored
while the driver can apply it.

R-2G0T3 concerns gaps, not overlong lines. Distinguish dropping until newline from testing an uncertain gap boundary
across checkpoints, and check both chunkings. Same agent owns the stream and can already send complete messages, no new
trust boundary shown.

Bucket other.

Confidence confirmed from source only.

possible_cover none identified. proposed_drop false.
