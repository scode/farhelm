# Deleting an ended session does not say what happens to the conversation or files

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

An agent has exited after a day's work. The user presses Delete in the session's top bar and reads "Deleting can stop
background jobs. Delete anyway:" and the session's title. The question does not say that the session goes together with
Restart's way back into its conversation, or that files in the user's own folder stay. Replace on the same session does
say that it discards the conversation.

## Details

Bucket: `other`. It is wording, at a step the user chose, but it is the question for the most common Delete.

`consequence` (`crates/gui/farhelm-gui/src/session_list/delete.rs:97`) returns "deleting can stop background jobs.
Delete anyway:" for an exited session. `with_tabs` puts a sentence about open terminal tabs in front of it when there
are any. The other states explain themselves, for example "Deleting discards this session". `question` (`delete.rs:166`)
adds the title and, for a managed checkout, what happens to the checkout. For a session in the user's own folder it says
nothing about files. Replace says "replacing discards the conversation" (`session_list/replace.rs:102`).

Fix: for example "The agent has ended. Deleting removes this session and can stop background jobs, and Farhelm can no
longer resume its conversation." Add that files in the session's folder stay when there is no managed checkout. Whether
the agent keeps its own copy of the conversation differs by agent and was not checked, so do not promise it. A header
test pins the present words. `interrupted-sessions-deleted-without-question.md` is about the paths where nothing is
asked at all.

Confidence: confirmed from source; nothing was run. Found in the whole-product user-experience review.
