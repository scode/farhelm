# A Claude Restart that starts fresh now says so

When Farhelm finds no saved copy of a Claude session's conversation, Restart still runs the start command, but the
session's bell now names the conversation it gave up and says how to try to reopen it (R-KFY26 in
`CONTRACT/sessions-restart.md`, R-NEB0H in `CONTRACT/notifications-notices.md`). `agents/claude.md` and
`using/stop-restart-resume.mdx` describe the fresh start without the notification, and the list of session notifications
in `using/session-list.mdx` doesn't have it.

What a user can trip over: a missing file doesn't mean the conversation is gone. It may have moved to another folder's
project directory with `/cd`, or a wrapper may give Claude another home that Farhelm can't see. Only sessions started
with the agent options can reopen it through Restart with; the text differs for sessions started from a command.
