# Refitting paired edit excerpts can replace the original leading byte offset with the size of a prior marker and context

Reviewed commit: eb504f00028141d71daba9ffbada30c5f3361bb6

## TLDR

Chat can label a difference thousands of bytes into a line as only tens of bytes from the start.

## Details

Review chat-4/l3 at eb504f00028141d71daba9ffbada30c5f3361bb6

Revised attribution. Suffix miscounting predates this patch. The leading marker is new. In
crates/farhelm-supervisor/src/direct_agent/transcript.rs:60,91,244,784-805 the first fit can retain an identical leading
marker, 32 shared ASCII bytes, the difference and some tail on each side. An event still over 128 KiB due to locations
takes :906 then :927-950. With 64 paired diffs and framing near half the 64 KiB body share, the final per-side allowance
is around 42 bytes. Both markers and the differing byte fit, but 32 bytes of context plus markers do not. The final
start is now the difference's offset in the previous excerpt, including the old marker, and the new leading byte count
replaces the original one. Check source accounting through each pass, retain original offsets or render marks once after
budgeting. This does not depend on a lost differing character.

Suggested bucket: other, diagnostic error. Confidence: confirmed by static analysis.

Possible coverage: R-BGGMT permits indistinguishable excerpts when markers and difference cannot fit, a different case.
