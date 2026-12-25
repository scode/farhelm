# A model ID with a space is saved in a template and refused only at launch

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user adds Model to a template and types a display name such as `Opus 5`, or pastes an ID with a space after it, which
cannot be seen in the box. Save succeeds.

Days later the template's shortcut is refused with "model id must be one literal non-option argument without whitespace
or control characters". The message does not mention the template, and a trailing space gives the user nothing to
notice.

## Details

Confidence: confirmed from source that the text saves and is passed on unchanged. That the refusal reaches the user in
exactly these words is likely and was not traced.

`apply_text` (`crates/gui/farhelm-gui/src/templates/editor.rs:1427`) stores the text as typed. `Draft::refusal`
(`templates/fields.rs:501-555`) checks a built-in agent's model only for being empty. Applying the template passes a
model the catalog does not list straight through (`templates/apply.rs:579-592`). `validate_model_id`
(`crates/farhelm-helm/src/launches.rs:1590-1602`) then refuses whitespace.

Fix: trim the text, and refuse a space inside it at Save. No model ID can contain one, so this needs no catalog.

Bucket: `other`.

Coverage: the plan `template-editor-refuses-bad-values.md` adds checks at Save and keeps free model text for agents with
a model choice. Its reason is models Farhelm does not know, which does not apply to text that can never be a model. The
change would fit there.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
