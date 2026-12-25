# A Claude Restart that starts fresh now says so, and is rarer

Once Claude has finished a turn in a conversation, Restart resumes it by its ID without looking for its file (R-KFY26 in
`CONTRACT/sessions-restart.md`). If Claude can't find the conversation, the session ends with Claude's own error, "No
conversation found with session ID", and Restart gives the same error until the user picks Replace. The pages below say
that a missing file always starts a new conversation.

Without a finished turn, when Farhelm finds no saved copy of the conversation, Restart still runs the start command, but the
session's bell now names the conversation it gave up and says how to try to reopen it (R-KFY26 in
`CONTRACT/sessions-restart.md`, R-NEB0H in `CONTRACT/notifications-notices.md`). `agents/claude.md` and
`using/stop-restart-resume.mdx` describe the fresh start without the notification, and the list of session notifications
in `using/session-list.mdx` doesn't have it.

What a user can trip over: a missing file doesn't mean the conversation is gone. It may have moved to another folder's
project directory with `/cd`, or a wrapper may give Claude another home that Farhelm can't see. Going back to an earlier
conversation needs one more finished turn there before Restart stops looking for the file. Only sessions started
with the agent options can reopen it through Restart with; the text differs for sessions started from a command.
