# When Farhelm cancels a permission request itself, it doesn't say which or what to do

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In a guarded session the user asks an agent for a large change. The agent asks for permission, and Farhelm cancels the
request because it can't show all of it. The user sees only a line such as
`the agent asked for permission with more text than Farhelm holds for the requests waiting on the user; the request was cancelled`.
They don't learn which file or command it was, that the agent was told no, or what would work. Asking again gives the
same line.

## Details

`cancel_permission` (`crates/farhelm-supervisor/src/direct_agent/acp.rs:5914-5926`) builds the warning from a fixed
reason. Its callers in `on_request` (3985-4175) have the request's title and paths at hand and don't pass them.
`withdraw_before_load` (2172-2186) quotes the title in a similar warning, so the wording is possible. The size limit is
256 KiB of changed text for all waiting requests (`MAX_PENDING_PERMISSION_BYTES`, 196). An image or a terminal in the
request has the same result.

After lost output or an ignored message, every request about a tool call that Farhelm didn't see start is cancelled,
again and again (`tool_state_lost`, near 4031, with the words from `ToolStateLoss::refusal`, 581-600). This lasts until
the agent answers a turn (3715) or `/clear` opens a new conversation (3245). Each warning describes one refusal. None
says that it goes on or what ends it.

A fix would name the request by its title, shortened and escaped, say that Farhelm refused it because it can't show the
whole action, and add the one step that helps for that cause: ask the agent for smaller changes, or, after a loss, let
the turn end and ask again. Another permission mode needs Restart with other settings and gives up the approval, so the
text should not press it.

Confidence: confirmed from source and from the tests
`a_small_edit_to_a_large_file_is_asked_about_and_a_large_one_is_not` and
`a_request_whose_action_cannot_be_shown_whole_is_cancelled`. Not observed: how often a real agent's requests meet these
limits.

Suggested bucket: `other`. The refusal is safe and the triggers are uncommon, but whoever meets one is stuck. It would
be `high` if ordinary work meets the limits often; `distant-edits-drawn-as-rewrite.md` makes the size limit easier to
reach.

Possible cover: R-2G0T3 requires the cancellation 'with a warning naming the cause' and explains why such a request is
not shown. It doesn't accept leaving out which action it was or what to do. The queued plan
`direct-approvals-show-the-action.md` adds more cancellations of this kind and could use the better message.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
