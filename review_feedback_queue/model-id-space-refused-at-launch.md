# A model ID pasted with a stray space is accepted, then refused at Launch in unclear words

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Copying a model ID from a web page often picks up a space at the end. The launcher's Model field accepts it and shows
what looks like the right model, because the space cannot be seen. Only Launch refuses it, with "Not launched. model id
must be one literal non-option argument without whitespace or control characters". The user sees a correct-looking name
and a sentence written for programmers that does not mention a space at the end. This happens even for a model that is
in the list.

## Details

Bucket: `other`. The launch is refused safely, the draft is kept, and typing the ID again fixes it.

`model_enter_target` (`crates/gui/farhelm-gui/src/launcher/model.rs:170-234`) trims the text only to test whether it is
empty. "gpt-6-luna " therefore matches no listed model and becomes a custom ID with the space in it. A paste strips only
line ends (`components/text_input.rs:1411`). `agent_refusal` (`launcher/request.rs:416-446`) checks the shape of a model
only for custom agents. The first check is `validate_model_id` in the helm
(`crates/farhelm-helm/src/launches.rs:1590-1607`). No model ID that passes it can contain whitespace, so keeping the
space gains nothing. A launch template can store the same value.

A display name such as "GPT 6 Luna" ends the same way.

Verify: `model_tests.rs` pins that " custom-id " is kept; follow that value to `validate_model_id`.

Fix: trim the ends when the text is applied, before comparing it with the list, and refuse whitespace inside it under
the field in plain words, such as "A model ID can't contain spaces."

Possible cover: R-KRCHY says an invalid combination cannot launch, not how the user is told.
`model-typing-joins-harness-default-label.md` reaches the same refusal by typing after a pick; its fix does not trim
pasted text.

Confidence: confirmed from source.

This finding came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. It rests
on reading the source; nothing was run.
