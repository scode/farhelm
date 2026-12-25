# Delete and Replace remove attached files without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user pastes screenshots into a session. They were on the clipboard and exist nowhere else. When the conversation gets
long, the agent writes a handoff note that refers to them, and the user presses Replace. The question says that
replacing kills the agent and discards the conversation. It does not say that the attached files go too. The new agent
opens the note, and the screenshots are gone. They are not in the trash.

Delete does the same. In a managed checkout its question even ends with "no files are deleted", which is meant for the
checkout but reads as a promise about everything. A session whose agent has ended is deleted from the list without any
question.

## Details

Bucket: `highest`. By an ordinary route, the only copy of something the user supplied is destroyed after a question that
lists other losses. Many attachments are copies of files the user still has, and the documentation says in one place
that they go with the session, so `high` is defensible.

Delete moves the session's attachments folder aside and removes it once the session's record is gone
(`crates/farhelm-supervisor/src/service/teardown.rs:782`). Replace creates a new session and then deletes the old one
(R-FHFW5), so it does the same. `consequence` and `MANAGED_CHECKOUT`
(`crates/gui/farhelm-gui/src/session_list/delete.rs:97` and `209`) and `replaced_program`
(`crates/gui/farhelm-gui/src/session_list/replace.rs:94`) do not mention attachments. The product documentation says it
in `website/src/content/docs/docs/using/work-in-a-session.mdx:70`, and not where it describes Replace and Delete.

Fix: when the session has attachments, add "Files you attached to it are deleted too" to both questions, and ask even
when the agent has ended. Change the checkout sentence to "no files in it are deleted". Carrying attachments over on
Replace, or moving them to the trash, would be a larger alternative.

Rules: R-A24HN (`CONTRACT/attachments.md`) specifies the removal. R-MSEN9 says that a confirmation authorizes only what
the question said.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.

Replace is a common way into this loss when the user starts over with the same instruction. The new agent is then given
a path to a file that no longer exists. `finish_replacement` (`crates/farhelm-helm/src/sessions.rs:5275-5385`) copies
the group, pin and mute and sends the ordinary Delete for the source. If the attachments were carried over, the old
paths would keep working. The bulk forms and the menu do not mention attachments either.
`replace-question-omits-folder-stays.md` is about what the same question fails to say is kept.
