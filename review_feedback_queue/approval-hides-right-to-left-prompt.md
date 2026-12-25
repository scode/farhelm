# A sentence that mixes Hebrew and file names shows its parts in the wrong order on an agent's surface

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When a directly integrated agent writes a Hebrew or Arabic sentence that names a file, the words before and after the
file name trade places on their row. "Delete X and not Y", written in Hebrew, can read as "and not Y, delete X".

## Details

Bucket: `high`. The text says something else than the agent wrote. An approval card showed the same fault, which was
fixed there.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-misc-1/f2`. That finding was about text cut off or out of order when it
wraps, which is why this file has the name it has. The rest of it is fixed: plan `approvals-show-hidden-text` kept an
approval card's text inside the card, and plan `terminal-scrolls-and-draws` put wrapped rows in reading order everywhere
(R-V21EK). What is left is the order within one row, wrapped or not.

A directly integrated agent's surface puts its text in a left-to-right isolate (R-67S0N, `HostSentence` in
`crates/gui/farhelm-gui/src/host_text.rs`). In a left-to-right line, each stretch of Hebrew is drawn from right to left,
but the stretches themselves follow each other from left to right. So in a sentence of Hebrew, a file name and more
Hebrew, the part read first stands leftmost, where a reader of Hebrew looks last. From source, not reproduced on that
surface; the same behavior is tested for approval cards (`check_own_direction` in `host_text.rs`).

A card's prose avoids it by going by its first letter (`HostSentence::by_first_letter`), while its commands, flags and
addresses stay left to right.

Fix: draw the agent's prose the same way, and leave commands, paths and code left to right. R-V21EK allows that only for
an approval card's prose today, so its text changes with it.
