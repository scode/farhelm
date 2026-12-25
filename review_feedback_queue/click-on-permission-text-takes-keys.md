# Clicking a permission request's text stops the keys it advertises

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user clicks the text of a permission request to scroll it or to select a part of it. The key line below still says
that the arrows and Enter choose an answer. Down now scrolls the text, Enter does nothing, and a message they start to
type doesn't appear anywhere. Nothing shows that the click moved the keyboard away from the prompt editor.

## Details

The details are a `scroll_stop` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:8480-8492`). Its `focus_stop` uses
`OnPress::Focus` (`crates/gui/farhelm-gui/src/components/mod.rs:652-664`), so a press anywhere on the text focuses it.
The arrows and Enter reach the request only through the prompt editor's hooks (`vertical` at 4716, `submit` at 3950), so
they stop working, while `y`, `a`, `n` and the digits are read by the whole surface and still answer. `ask_hint` (6755)
looks at the options and the draft and not at focus. The focus ring is drawn only for keyboard focus, so a click leaves
no mark.

Tables in the transcript already avoid this: their press rule is `OnPress::Keep`, so that the prompt editor stays ready
to type in. A fix could use the same rule here. Tab would still reach the details for the scroll keys.

Confidence: confirmed from source. Suggested bucket: `other`: one click in the editor puts it right, and the letters and
buttons work throughout.

Possible cover: R-7Q1B1's detail says 'Like the permission details, a press on it takes focus from the editor.' It
specifies the behavior and gives no reason for it.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
