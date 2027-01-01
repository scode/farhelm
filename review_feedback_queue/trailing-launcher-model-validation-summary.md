# Launcher summary omits when and where malformed model IDs must be refused

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

The summary lets a future launcher change defer invalid model feedback until Launch or show it away from the model
field.

## Details

Review report validation-1/l3 on 521162a8893512c0f3eacbb95b53143a0d08c364

Compare R-BFTM7 at CONTRACT/launcher-composer.md:139-141 and :670-673. With a selected harness that accepts custom
models, a reader could keep a 257-byte ID unapplied, block Launch and explain the refusal only in a launch banner. That
satisfies the summary even though the detail requires a plain reason under Model when applied. The current
implementation already provides field feedback. Add the field-local refusal and a specific pointer to the ID
restrictions to the summary.

Suggested bucket: other, spec gap only. Confidence: confirmed by text.

Possible cover: R-BFTM7 detail, no exception.

Proposed drop: none.
