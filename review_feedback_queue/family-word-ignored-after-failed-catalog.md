# After the model list fails to load, Enter on a short model name does nothing and gives no reason

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

When the list of models could not be loaded, typing a short name such as opus in the launcher's model field and pressing
Enter has no effect, and nothing at the field says why. Other typed names are accepted as custom models in the same
state. When the user leaves the field it shows Harness default again, so the choice is dropped.

## Details

Bucket: `other`. It needs a failed model list read, a Retry is visible, and only a typed word is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gui-launcher-form-4/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-PZTP9 supports not storing the family word; it does not address a failed read.

Location: `crates/gui/farhelm-gui/src/launcher/view/model_field.rs:189`

model_enter (crates/gui/farhelm-gui/src/launcher/view/model_field.rs:189-195) returns early when self.catalog is None,
no row is highlighted and is_catalog_family_word(typed) holds. Its comment justifies this as waiting for the pending
answer, but the condition does not consult self.catalog_error. After a failed read the catalog stays None and
catalog_error is set (crates/gui/farhelm-gui/src/launcher/view.rs:510-517); nothing reads it again except the Retry
button (view.rs:1773-1777). model_row draws 'Loading models…' only while catalog_error is None (model_field.rs:316-322),
so the hint changes to the agent's count, which is zero for an empty catalog. No model error is set. On blur,
close_model_list restores the chosen model's text (model_field.rs:289-294). Partial mitigation: the form shows 'Couldn't
load model list: …' with Retry above the model choices (view.rs:2231-2233, 2302 on), which is why this is not worse.
Tests claude_family_words_wait_for_their_full_ids and a_family_word_waits_for_the_release_catalog
(view_tests.rs:3198-3283) cover only the pending read.

How to verify: source reading only; not executed.

Fix: when catalog_error is set, set the field's error to say the short name needs the model list and to retry or enter a
full model ID; add a test with a failed read.

Confidence: confirmed from source.

Possible cover: R-PZTP9 (Enter stores the full ID, never the family word) supports not storing the word, but does not
address a failed read; R-0GZCQ asks for a concrete error on a failed operation.
