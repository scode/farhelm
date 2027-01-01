# A thought can show a blank folded preview when its first formatted line contains only spaces

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A thought that opens with a line of spaces in inline code can show only the thinking label and line count even with
readable text on the next line.

## Details

Review report chat-1/l12 on 18d7e2bcafc2980fb3e4dd0f62db60da7c0a0a1d

R-F20D9 in crates/gui/farhelm-gui/src/direct_agent/CONTRACT.md:845 requires the first line with visible text. In the
same directory transcript.rs:2816–2830 checks the original line before thought_line at :3256–3262 strips formatting. The
backticks count as visible at :3731–3734, but :4122–4133 returns just the whitespace inside them and :4256–4265 emits
that content as code. The next line stays inside the closed drawer. Check the order of the visibility and formatting
steps against thought_markup_starts_at_the_first_visible_line at :5889, which covers raw blank lines only. Apply
BodyLine::visible (:3243–3247) after thought_line while retaining the existing fence state and total line count.

Suggested bucket: other, a narrow preview error. Opening the thought still reveals the text.

Confidence: confirmed by source, no execution.

Possible cover: none

Proposed drop: none
