# The warning that Restart cannot resume stays open after Restart with has fixed it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm warns that an agent has not reported its conversation: "Until it does, Restart cannot resume this conversation",
and asks for feedback. The user finds the conversation's ID and uses Restart with to continue it. From then on Restart
works, but the warning in that session's bell is never marked resolved. It goes on saying that the work cannot be
resumed. When the agent merely reports late, the same warning does resolve.

## Details

The text is `hook_silent_text` (`crates/farhelm-supervisor/src/service/notifications.rs:222-250`).
`resolve_session_notifications_if_current` (`crates/farhelm-supervisor/src/store.rs:6498-6530`) updates only
notifications of the current launch. Restart with starts a new launch, so the older warning no longer matches when the
new launch reports its conversation. The warning about a withdrawn resume offer goes through the same update.

To verify, post the warning on launch 1, relaunch, capture a conversation on launch 2 and read the notifications. A fix
resolves both kinds of warning from earlier launches once a later launch of the session can be resumed. The words "this
conversation" can then name one that was left behind, if the user started afresh, so "Superseded by a restart" may be
truer than "Resolved".

Confidence: confirmed from source, not run. Suggested bucket: `other`: opening the list turns the bell grey, and Clear
all removes the entry.

Possible cover: R-W6C2T (`CONTRACT/notifications-notices.md`) says that "older launches' notices stay". Its detail gives
no reason.

This came from the whole-product user-experience review. It rests on reading the source and the rules; nothing was built
or run. Main at `f3cacd97a` still behaves this way.
