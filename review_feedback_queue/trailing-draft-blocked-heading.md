# Draft citation checker can miss the Blocked heading after a Markdown code span

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A valid plan that explains Markdown syntax can still make unrelated checks fail while its question mentions a draft
rule.

## Details

Review report tooling-1/f1 on b6c5cc9ee249e42acc199784358d274e0cb7a67a

scripts/plans-queue.py:359-385 ignores backtick fence openers with another backtick in their info string. A same-line
code span delimited with three backticks at the start of a paragraph is therefore ordinary text.
scripts/spec-for:559,803-817 instead opens a fence and waits for a separate closing line. At 4410-4423 that hides
subsequent Blocked or Decisions headings. The unknown-ID check at 5415-5427 then reports the executor’s question. The
same divergence affects queued_question_ids at 4436-4439. Compare the two scanners with a plan containing such a span
before the question and align their opening rules for plan Markdown.

Suggested bucket: other, narrow maintainer tooling false positive.

Confidence: confirmed by source for that Markdown shape. No execution.

Possible cover: none

Proposed drop: none
