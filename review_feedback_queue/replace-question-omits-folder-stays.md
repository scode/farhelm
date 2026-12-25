# Replace's question does not say that the folder and its uncommitted work stay

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent went off track in a checkout that Farhelm made, and the user wants to start over on the files as they are.
Replace does exactly that. Its question, though, says only that replacing kills the agent and discards the conversation,
and that a fresh session with the same settings takes its place. A user with uncommitted work cannot tell whether it
survives. Anyone who has seen Delete's question on the same session, which says that the checkout's folder moves to the
trash, has reason to expect the worst and cancels.

## Details

`crates/gui/farhelm-gui/src/session_list/replace.rs` builds the question from `replaced_program` (about 74-120),
`SUCCESSOR` (69: "a fresh session with the same settings takes its place:") and the title. The menu's hint is "Fresh
conversation, same settings" (`session_list/menu.rs`, about 1178). Delete adds `MANAGED_CHECKOUT` when the session is in
a checkout Farhelm made (`session_list/delete.rs:200-201`). Replace has no counterpart.

The files do stay. The helm creates the replacement in the source's own folder before it deletes the source
(`crates/farhelm-helm/src/sessions.rs:5180-5199` and 5275 on), and any session in the checkout keeps it alive (R-QQ90R).

A fix says it in the question, for example "a fresh session in the same folder, with the same settings, takes its
place", and adds for a checkout Farhelm made that its files stay.

Confidence: confirmed from source. Suggested bucket: other, because nothing is lost and the cost is avoidable doubt at a
red question. R-FHFW5 says that the same directory is used and R-GG433 that the question exists. Neither says that the
user need not be told. `delete-question-omits-attached-files.md` is about something the same question leaves out that is
lost. This came from the whole-product user-experience review.
