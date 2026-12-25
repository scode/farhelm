# Ctrl+C leaves attached files, and a second press stops the agent

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

While the agent works, you drop a screenshot into the editor and type a line, then change your mind and press Ctrl+C.
The text goes and the screenshot stays. You press Ctrl+C again to clear the rest, and the agent's turn is stopped, with
the screenshot still there. With only a file attached, the first press already stops the agent. The guide says that
Ctrl+C clears a draft first.

## Details

`interrupt` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4294-4323`) looks only at the editor's text. With text it
clears the text and keeps the attached files. Without text it cancels the turn, whether or not files are attached.
Elsewhere files alone count as a draft: `has_draft` (4458) says so, and Enter sends them as a prompt.

A fix is to clear the files with the text and to let a press with files alone clear those before a further press may
stop the turn. If files are meant to stay, the guide should say so
(`website/src/content/docs/docs/using/work-in-a-session.mdx`).

Confidence: confirmed from source.

Suggested bucket: `other`. It takes an attached file, a running turn and Ctrl+C used to clear. The agent can be told to
go on, though its work was cut short.

Possible cover: `R-DBDAA` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` says that Ctrl+C "clears draft text
first; else" stops the turn. It explains why files hold back Escape's take-back and gives no reason for Ctrl+C passing
over them. An open planning branch, `plans/chat-message-redesign`, keeps today's behavior. It is not on main.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
