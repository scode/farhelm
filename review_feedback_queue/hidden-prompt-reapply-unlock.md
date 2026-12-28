# Reapplying a template can silently unlock a prompt with hidden characters

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A freshly loaded prompt can look like ordinary editable text even when it contains hidden characters.

## Details

Independent check. Main templates/apply.rs:291–299 calls edit_prompt for every explicit replacement. The reviewed
version already called it for unequal replacements at :248–251, yet launcher/view/shown_text.rs:149 retained stale edit
provenance across A→B→A. The cited main source alone does not establish that edit_prompt now invalidates that
provenance. The launcher/l10 comparison was not supplied.

### Source from `messages/l5`

Change under review: 67fc6b81961a3bcea80390fd1028c02bbccd9c99

Location: `crates/gui/farhelm-gui/src/launcher/view/shown_text.rs:149`

Synthesis clarification: codes remain visible. The failure is that the user can edit the loaded value and the read-only
hint is missing. launcher/view.rs:1339-74 applies the batch and resyncs without clearing opened.prompt. :1434-45 sets
the read-only state from this stale provenance. launcher/view_tests.rs:2980-3020 covers xmine followed by a different
value, not a return to A. Confirmed the stale value survives replacement. Under crates/gui/farhelm-gui/src,
launcher/view.rs:881,1175-77 remember the last manually edited prompt. templates/apply.rs:250 changes the draft without
invalidating this marker. After editing hidden text A, applying B and then loading A again,
launcher/view/shown_text.rs:149 treats equality with the old edit as proof of manual entry. This bypasses the protection
at launcher/view.rs:2476. R-C4JRZ requires fresh judgment on replacement. launcher/view_tests.rs:2980 exercises a
different replacement value. Track edit provenance with the draft, including undo, and cover returning to an equal value
after replacement.

Suggested bucket: other, requires a particular template sequence.

Confidence: confirmed by source.

Possible cover: none

Proposed drop: none

### Related evidence from `templates/l8`

Change under review: 67fc6b81961a3bcea80390fd1028c02bbccd9c99 (#6325, neighbouring launcher change)

Location: `crates/gui/farhelm-gui/src/launcher/view/shown_text.rs:149`

crates/gui/farhelm-gui/src/launcher/view.rs:1176 remembers manually edited text A. A template setting B and another
setting A both replace the draft (templates/apply.rs:246-251, farhelm-proto/src/launcher.rs:1105) without clearing that
memory in launcher/view.rs:1339-1375. Even Clear at :1989-1993 leaves it. launcher/view/shown_text.rs:149-152 then
treats restored A as edited. This violates CONTRACT/session-creation.md:386-391 R-C4JRZ, “Another template that replaces
an edited prompt loads a new value, which is judged afresh.” Track whether a batch supplied the prompt and reset edit
ownership on replacement. launcher/view_tests.rs:2980-3024 only checks two loaded messages different from the manual
edit.

Suggested bucket: other, editable instead of locked, still visibly escaped. Confidence: confirmed from source.

Possible cover: neighbouring launcher group #6325. No acceptance in R-C4JRZ.

Proposed drop: none

Revision: established the intervening replacement path and attributed it to the later launcher change.

### Related evidence from `launcher/l10`

Change under review: 67fc6b81961a3bcea80390fd1028c02bbccd9c99

Location: `crates/gui/farhelm-gui/src/launcher/view.rs:1374`

Source only, affects both immediate and waiting batches. Paths under crates/gui/farhelm-gui/src. Edit a message A
containing hidden text, apply a template replacing it with B, then a template loading A. The edit sets opened.prompt at
launcher/view.rs:1176. templates/apply.rs:247–252 updates the draft, but launcher/view.rs:1348–1375 never resets that
edit marker. launcher/view/shown_text.rs:149–152 treats A as edited again and :174–175 still spells the characters out
but leaves the box editable. CONTRACT/session-creation.md:386–390 R-C4JRZ requires fresh judgment.
launcher/view_tests.rs:2973–3023 only tries different final text. Carry explicit prompt replacement through the batch
like model_set and clear the edit marker on replacement, including equal text, preserving it on omission.

Suggested bucket: other, wrong editing state with codes still visible

Confidence: confirmed from source

Possible cover: none

Proposed drop: none

Revision: git blame of launcher/view/shown_text.rs:149–151 identifies #6325 as the origin of the content equality
exception. Cross-group interaction, not introduced by #6323. launcher/view.rs:1434–1445 applies this policy on resync.
