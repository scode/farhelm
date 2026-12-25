# An unclosed quote in permission flags is reported as missing flags

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user picks custom approvals for a template, types flags with a quote they forgot to close, and presses Save. The
message says "Custom permissions need permission flags", though the flags are there in the box.

The line under the box gives the right reason, that the flags are invalid. The two messages disagree, and the one that
answers Save is wrong.

## Details

Confidence: confirmed from source and a test.

`apply_text` (`crates/gui/farhelm-gui/src/templates/editor.rs:1404-1455`) stores no flags when the text cannot be split
into words. The checks at Save, `check_template_shape` and then `Draft::refusal` (`templates/fields.rs:512-517`), see
none and say so. The line under the box comes from the parser itself through `components/custom_flags.rs`.
`templates/editor_tests.rs:2048-2056` pins the wrong message.

Fix: keep the raw text and give the parser's reason at Save, as the wrapper prefix field does.

Bucket: `other`. The right reason is on the screen too.

Coverage: none found.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
