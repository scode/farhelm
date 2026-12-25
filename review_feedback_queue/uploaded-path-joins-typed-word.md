# An attached file's path is typed with no space before it, so it joins the word just typed

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user types "fix the layout in" and pastes a screenshot. The prompt becomes "fix the layout in/home/…/pasted-1.png ".
In a shell tab, `cat` followed by a dropped file becomes `cat/home/…`, which fails. If the upload is slow and the user
keeps typing, as Farhelm invites them to, the path lands in the middle of a word. They have to go back and repair the
prompt, and an agent may not recognize the joined text as a path.

## Details

`Uploaded::typed` (`crates/gui/farhelm-gui/src/terminal/attachments.rs:582`) returns the shell-quoted path followed by
`PATH_SEPARATOR` (`:82`), one space. `upload_input` and `attachment_uploaded`
(`crates/gui/farhelm-gui/src/terminal/attached.rs:1871`, `:1902`) send it as a paste as soon as the upload ends. The
comment on `PATH_SEPARATOR` explains why a trailing space stops a second path from joining the first; text the user
typed is not mentioned.

Fix: type a leading space as well when the cell before the cursor is not blank, which the terminal view can read, or
when the user has typed since the paste. A path that lands in the middle of a word would still split it; waiting for a
short pause in typing would help with that. Chats are not affected, since they show a chip. To verify, type a word,
attach a file and read what is sent; the present tests expect the path and one trailing space.

Confidence: confirmed from source for the text sent. How each agent shows a pasted path was not checked. Suggested
bucket: `other`, because it is easy to see and repair, although it recurs in an everyday action.

Possible cover: R-FSQB0 and R-PGWZB (`CONTRACT/attachments.md`) say that the path goes in at the cursor. Neither speaks
of spacing.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
