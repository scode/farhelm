# A long second line can strand half the edit budget while another file is shortened

Reviewed commit: eb504f00028141d71daba9ffbada30c5f3361bb6

## TLDR

Chat can omit thousands of lines that would fit in an edit preview when another file has a long line.

## Details

Review chat-4/f1 at eb504f00028141d71daba9ffbada30c5f3361bb6

Static analysis of crates/farhelm-supervisor/src/direct_agent/transcript.rs:224-246,686-718,727-735,765-778,811-824.
Shares use raw lengths. Once two new files both exceed half the 32 KiB budget, both get 16 KiB. If the first has one
short line followed by a line larger than the whole budget, first_lines correctly retains only the short line but nobody
reuses the balance for the second file's ordinary lines. The same applies across two sides. R-BGGMT requires unused room
to go to the parts or sides needing it. The test at :3516-3556 covers small input sizes, not small achievable prefixes.
Reallocate the slack after measuring whole-line prefixes before finalizing cuts.

Suggested bucket: other, avoidable loss of preview detail with accurate totals. Confidence: confirmed from source.

Possible coverage: R-BGGMT
