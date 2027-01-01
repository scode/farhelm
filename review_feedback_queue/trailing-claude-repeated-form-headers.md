# Claude forms with repeated headers leave indistinguishable questions on review

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

When Claude gives two questions the same short heading, the final review shows the heading twice without either
question. Users must go back into each step to check which answer belongs where.

## Details

Review report questions-1/f1 on 02a797f583a0362c5da793d1b08ff0a9c1047d7e

crates/farhelm-supervisor/src/direct_agent/claude/forms.rs:50-55,78,119-142 uses the header as title and stores the
distinct question in description. Only question text has to be unique.
crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1945-1963,2007-2020 shows only title and answer for these
ordinary forms. Trace the two same-header questions in claude_form_answers_follow_handles through review. Include the
description at least for repeated titles, or use the full question as title. The SDK mapping itself remains correct.

Suggested bucket: other, review usability. Confidence: confirmed by source.

Possible cover: R-YC4WY requires each field on review but only consequential forms require full scope.

Proposed drop: none
