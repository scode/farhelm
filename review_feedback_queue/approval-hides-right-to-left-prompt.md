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

## Additional evidence through a0074f6b

### Standalone question prose can swap the order of Latin names in a right-to-left sentence

Reviewed commit: 66f4bfc9cdba803844c6c5cc1ec92d30e9db4202

Likely, based on source inspection. A Hebrew question containing two Latin file names can read as asking about the
opposite file.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `questions-4/l22` at `crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1179`.

crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1171-1184,1369-1407 places each standalone question and
field title into a default host sentence. ../host_text.rs:485,946 forces a left-to-right isolate even for prose starting
in Hebrew. Compare the existing shaping assertions at ../host_text.rs:2870-2893: the order of src and docs switches
relative to standalone prose. The isolate encloses the entire host value in both cases. Extend the first-letter
treatment to standalone form prose and update the direction rule accordingly, preserving literal command and address
handling. Check the drawn order rather than just accessible strings.

Suggested bucket: other, misleading display for mixed-language prose. No automatic action established.

Confidence: likely from the shared shaping path and its existing test premise, no rendering performed.

Possible cover: warnings-2/l15 concerns different approval hover elements. components/CONTRACT.md:229-241 R-V21EK
specifies LRI generally and first-letter direction on cards, but only explicitly accepts Linux wrapped line reversal,
not within-line changes to question meaning.

Proposed drop: none Confidence update: confirmed the direction error from source. GUI host_text.rs:30-36 explicitly
calls out the swapped names for prose drawn as its own sentence. Lines 506-515 explain the first-letter treatment.
view/question_dock.rs:1171-1184 draws that exact standalone sentence shape without it. No execution or observed
rendering claimed.

### Approval requester title and host hover help still force mixed Hebrew prose into left-to-right order

Reviewed commit: d772fa9d8995110fc35c75e33432d5a10b8346b1

Reading a requester's full title on hover can reverse the order of two file names compared with the title on the card.

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `warnings-2/l15` at `crates/gui/farhelm-gui/src/approvals/card.rs:327-352`.

Commit `d772fa9d8995110fc35c75e33432d5a10b8346b1` (new direction requirement, inherited hover rendering)

Under crates/gui/farhelm-gui/src, components/CONTRACT.md:69-72,235-241 requires first-letter direction for standalone
approval names and titles. approvals/card.rs:327-352 shows them as bare text but passes each alone to
HoverHelp::sentence without by_first_letter. components/mod.rs:224-226, layers/tooltip.rs:1018-1023 and
host_text.rs:1731-1736 render that sentence, so host_text.rs:945 selects LRI. Compare the exact ordering distinction at
host_text.rs:2874-2892. Use the card's prose helper for these standalone help sentences and check hover direction too.
Source analysis only.

Suggested bucket: other, conflicting presentation of the requester, no changed target established.

Confidence: confirmed for the wrong isolate.

Possible cover: R-3PVQA requires the hover title. R-V21EK accepts reversed wrapped rows on Linux only, not swapped words
within a line.

Proposed drop: none.
