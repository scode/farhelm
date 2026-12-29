# A short command sampled at an intermediate drag width can still leave a shell idle after input

Reviewed commit: 83becce09e3e70b50f93d61ec2204311cf3b688e

## TLDR

Typing immediately after resizing can still leave a shell marked idle and in its old list position.

## Details

Review misc-5/l1 at 83becce09e3e70b50f93d61ec2204311cf3b688e

Source only. At crates/farhelm-supervisor/src/service/ticker.rs:698-728,750-754 only the last requested width carries
the input clearance. In crates/farhelm-supervisor/src/hosts/terminal.rs:3392,3414-3431,3449-3471 the size watch and
input queue compete independently. After a first resize was sent and a second requested, input can win and be written
before the second resize. A sample seeing short output at the first width before the final resize record re-arms
suppression at ticker.rs:775-793 and replaces the comparison at 835-853. If the final width leaves the same short lines,
nothing records work. The tests at 4740 and 4791 assume intermediate text is only redraw and provide different output at
the final size. Check the same sample sequence with unchanged text at the final size. Distinguish a pre-input
intermediate capture from one that can already contain the echo, or order resize and input delivery so the latter cannot
happen. Synthesis scope: the missed transition requires an idle reader relying on change counts, same-height widths with
short lines and unchanged final text. At ticker.rs:290-318,853-878, recognized Working still dates activity and entering
Waiting dates it independently. Direct-agent protocol work is separate. service/grid_stream.rs:1213-1229,1263-1275 and
connection.rs:518-549 distinguish a queued key/text or completed nonempty paste on the agent terminal from mouse, focus,
empty input, unfinished paste and sibling tabs. Submission for the hook timer is a separate test. The resize journal
does not order the independent input and size queues.

Suggested bucket: other, timing-dependent missed status and ordering. Confidence: confirmed by source, no execution.

Possible coverage: R-R1Z4Y and R-T1YQK exclude passive redraw only. R-HSP22 covers heuristic status generally.
