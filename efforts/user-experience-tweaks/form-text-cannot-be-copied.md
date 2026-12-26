# The text of a waiting question form can't be selected or copied

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks whether to follow a design at some address, or whether a certain path is right. The user wants to open the
page or look at the file first. The address is not a link, and dragging over it selects nothing, so they have to retype
it. The text can be copied only after the question has been answered.

## Details

`dock_prose` (`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:1148`) draws the message, descriptions and
options as sentences without any selection handling. `copy_selection`
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:6118`) copies only rows of the transcript, and the only text in the
form that can be selected is what the user typed into its text box. A waiting form is no transcript row, so there is
nothing else to copy from.

A fix could add a copy control for the question, or let the form's lines be selected as transcript rows are. Neither
turns agent text into a link. `permission-request-text-cannot-be-copied.md` reports the same lack for permission
requests, which `ask_bar` draws; one approach could serve both.

Confidence: confirmed from source that the form offers no way to copy. Not checked: whether the agent usually repeats
the same words in its reply.

Suggested bucket: `other`.

Possible cover: R-YC4WY says that none of the text is a link and gives untrusted text as the reason. It says nothing
about copying. R-NZ6AQ mentions a selection of its own only for the form's text field.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
