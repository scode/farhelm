# The strip above the prompt has no hover help for anything on it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A band above the prompt shows Model, Effort and Permissions, and ends in "· exp". You want another model, so you click
its name and then rest the pointer on it. Nothing happens, and nothing mentions that typing `/model` changes it, so the
model seems fixed at launch. In a narrow window a long model name is cut, and hovering doesn't show the rest. "exp"
could mean anything. Its explanation, that Farhelm draws this session itself and that this is experimental, stands on
the first line of the conversation, which is soon out of sight.

## Details

`ribbon` (`crates/gui/farhelm-gui/src/direct_agent/view/prompt_strip.rs:512-583`) draws each label and value as plain
text, cuts a value that doesn't fit, and gives the whole value to assistive technology only. The mark is a plain element
with no help, role or accessible name (475-477; its text is `EXP_TEXT` at
`crates/gui/farhelm-gui/src/direct_agent/view.rs:1218`). The file has no hover help at all, while the conversation's
rows and tables use it.

The app's text mentions `/model` and `/effort` only in the menu that typing `/` opens and in an error after a wrong
value.

A fix is hover help on each part, without a Tab stop: the whole value and "Type /model to change" on Model, the same for
Effort, how the permissions are chosen on Permissions, and the notice's sentence on the mark, which also needs an
accessible name.

Confidence: confirmed from source.

Suggested bucket: `other`.

Possible cover: `R-QHC43` in `CONTRACT/direct-agents.md` says "The strip only shows. Nothing on it is a button or a Tab
stop." `R-X7A0R` keeps the mark quiet so that it costs no height, and says that a badge elsewhere also says
"Experimental" in its accessible name. Hover help conflicts with neither.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
