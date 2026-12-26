# Restart's question names only what it stops and ends in a dangling colon

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A working agent seems stuck and the user presses Restart. The question reads "Still running - restarting stops the agent
and its whole process tree first:" and then goes straight to Cancel and a red Confirm restart. The colon announces
something that is not there, as if the session's name had failed to load. The question also leaves out what the user
needs in order to decide: the agent then continues the same conversation, and open terminal tabs keep running. Stop,
Delete and Replace all close the tabs, so a user has reason to fear the same here and cancels a harmless action.

## Details

`CONSEQUENCE` in `crates/gui/farhelm-gui/src/session_list/restart.rs:399-400` ends with a colon, and `question`
(412-433) adds it as the only line. Delete and Stop end with a colon because the quoted session title follows on its own
line. The question is drawn beside the button without its own title "Restart session" (`prompt.rs:1132-1170`), so
nothing completes the sentence. That the agent resumes the conversation is said only in the hover help of the confirming
button. R-RS0C3 keeps terminal tabs running across a Restart. The Replace question on the card of an interrupted session
ends in the same dangling colon, because `question` in `session_list/replace.rs` leaves out the title there.

A fix, for example: "The agent is working. Restart stops it and its processes, then resumes this conversation. Terminal
tabs stay open." End the Replace question on the card with a period too.

Confidence: confirmed from source. Suggested bucket: other, because it is wording. R-T55JR requires the question to name
what is stopped and does not forbid saying what is kept. What a Restart without a question fails to say about background
jobs is recorded in `restart-kills-background-jobs-unannounced.md`. This came from the whole-product user-experience
review.
