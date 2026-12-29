# Golden publication instructions fail for output directories containing spaces

Reviewed commit: b340378df6c1fe08b12e09175182abe506ac854d

## TLDR

A successful boat update can print a publication command that fails when copied as directed.

## Details

Review tooling-1/l7 at b340378df6c1fe08b12e09175182abe506ac854d

.agents/boat.md:97-99,156-169 allows a new or empty output directory and directs the operator to run the last command.
scripts/boat/boat-tests.ts:759-761,954-957 accepts a path with spaces and passes its absolute form to picturesAdvice. At
:927 the command interpolates the path without shell quoting, so whitespace separates the capture path into multiple
arguments. scripts/gui-goldens.py:378-387 accepts a single path and rejects extra arguments. Quote the full path as one
shell word and cover this in the advice test at :1199-1203. Static analysis only.

Suggested bucket: other, an operator can correct the printed command manually. Confidence: confirmed.

Possible coverage: none
