# A file dropped while answering a question goes to the next prompt unseen

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent asks what an error looks like. The user writes `see the screenshot` in the form and drops the file on the
session. It uploads, and nothing says that it isn't part of the answer. They submit, and the agent gets only the words.
The file turns up later beside the prompt editor and may go out with an unrelated prompt. Pasting the image into the
answer instead does nothing and says nothing.

## Details

The drop target is the whole view (`crates/gui/farhelm-gui/src/direct_agent/view.rs:10141`), and `offer` (5779-5808)
always adds files to the prompt's attachments. While the user is in the form, `composer` returns `None` (8712), so
`attach_strip`, which draws the prompt's files, isn't drawn (10039). `closed_chips` (8893) draws them only once the
agent has ended. `follow_dock` puts a form away for a busy editor only as long as the user hasn't taken the form up
(`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:499-509`), with the comment that the user has to see
whatever filled the editor. An answer has no place for files.

The prompt editor takes paste over with `on_paste` and uploads files and images (8751). The form's text box has none
(`question_dock.rs:1436-1452`), so the text component gets the paste. Our own notes say that it would drop files or an
image and insert at most a path (`components/text_input.rs:103-106`).

A fix could refuse a dropped or pasted file while the form is in use and say that answers can't carry files, or keep the
upload and show it with words that it goes with the next prompt.

Confidence: confirmed from source for the dropped file. For the pasted image it is likely: what the text component does
was taken from our notes and not checked in its code.

Suggested bucket: `other`, close to `high`: the user believes that the agent got a file it didn't, but the file isn't
lost.

Possible cover: R-YC4WY says that what the user drops goes to the editor and puts the form away until the user acts on
the form. It doesn't say what happens after that. R-1S9PD covers the prompt editor.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
