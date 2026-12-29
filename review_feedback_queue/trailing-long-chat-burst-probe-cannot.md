# Long-chat burst probe cannot detect permission requests processed out of order

Reviewed commit: 15a24f9045b8ffc937a41ff2b5286cf550694fe7

## TLDR

The long-chat benchmark can pass when the app processes a permission question after text that was supposed to follow it.

## Details

Review chat-6/l3 at 15a24f9045b8ffc937a41ff2b5286cf550694fe7

crates/gui/farhelm-gui/src/direct_agent/tests/rendering.rs:1123-1159 claims a reordered batch cannot look like success.
Burst withholds everything until slot 3 and only checks the final text, question and draft. Inspect
crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1330-1342,1444-1457. The question appends to asks independently of
the keyed text amendment. Applying the tail before the question gives the same checked state. Individual delivery checks
separate frames and cannot establish burst order. For order coverage observe the event sequence at application in the
untimed probe or use an order-sensitive intermediate effect.

Suggested bucket: other, a gap in maintainer test coverage only. Confidence: confirmed by source, no runtime observation
or claim that production reorders.

Possible coverage: none

### Additional evidence from codex-7/l10

Not highest. Blame assigns the entire correction and permission ordering probe at :1122-1137 to 15a24f9045. It does not
exist in the parent of #6996. Its final observations at :1140-1158 can detect reversed correction and tail but cannot
establish the permission’s position inside an undrawn burst. No such assertion introduced by this group.
