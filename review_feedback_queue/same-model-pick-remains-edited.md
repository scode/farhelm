# Picking a model suggestion matching edited hidden text leaves the template model editable

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A picked model containing hidden characters can stay editable instead of showing the read-only hint.

## Details

Independent check. Main templates/editor/rows.rs:615–624 explicitly invalidates input.loaded on a suggestion pick,
including equal IDs. Reviewed templates/editor.rs:823–841 used edited to determine locking. The cited main source does
not establish how invalidating loaded resets editability and restores the read-only hint required by
CONTRACT/templates.md:398–405.

### Source from `messages/l9`

Change under review: 67fc6b81961a3bcea80390fd1028c02bbccd9c99

Location: `crates/gui/farhelm-gui/src/templates/editor.rs:823`

Confirmed suggestion availability. Under crates/gui/farhelm-gui/src, templates/editor/rows.rs:562-585 assigns the
clicked ID even if identical. templates/editor.rs:581-582,823-841 infers replacement from unequal drafts. If the user
first enters that exact hidden model, the probe matches and edited stays true. Compare templates/editor_tests.rs:3390
with the full ID instead of the prefix. Explicitly reset edited on the suggestion action. CONTRACT/templates.md:404-405
identifies a picked suggestion as a replacement.

Suggested bucket: other, same model bytes and still escaped.

Confidence: confirmed by source for behavior. Interprets an explicit assignment of the same ID as a pick under R-FFS9P.

Possible cover: none

Proposed drop: none
