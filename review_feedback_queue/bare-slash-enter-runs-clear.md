# A bare slash and Enter run /clear at once

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You have worked with an Antigravity (Farhelm) agent for an hour. You type `/` to see which commands there are and press
Enter. The highlighted row was `/clear`, so Farhelm starts a new conversation at once. The screen empties, the agent no
longer knows the task, and nothing says how to get the old conversation back. If prompts were waiting behind a
permission request, they are deleted. `/c` and Enter does the same to someone on the way to an agent's own `/compact`.

## Details

`Builtin::ALL` lists `/clear` first (`crates/gui/farhelm-gui/src/direct_agent/slash.rs:226`), `entries` puts Farhelm's
commands before the agent's and matches by prefix, and `default_highlight` falls back to the first row (427-449). Enter
runs the highlighted row, and `run_slash` sends the command without a question
(`crates/gui/farhelm-gui/src/direct_agent/view.rs:5300-5387`). On an idle agent the host then starts an empty
transcript. While a permission request or form waits, it deletes the queued prompts and keeps the conversation
(`crates/farhelm-supervisor/src/direct_agent/acp.rs:3097-3145`).

The code itself treats the row as a hazard: a comment in `choose_clicked_row` in the same view says that clearing the
highlight would be worse on a bare slash, because the next Enter would run `/clear`.

The old conversation can usually be reopened by someone who knows how: the Antigravity page of the docs describes
listing conversations on the host and pasting an ID into the launcher. Nothing in the app says so, and it was not
checked that the list includes a conversation opened this way. Deleted queued prompts have no way back.

The maintainer has ruled out a menu that needs Enter twice ("No two-Enter slash menu" in
`efforts/direct-agent-slash-and-clear.md`). That leaves listing `/model` and `/effort` first, or highlighting `/clear`
only once its name is typed far enough to mean it. The same effort lists the default on a bare slash as an open
question. An open planning branch, `plans/chat-message-redesign`, proposes `/model` as the default there. It is not on
main.

Confidence: confirmed from source.

Suggested bucket: `highest`, with doubt. Written prompts are deleted for good by one ordinary key, and earlier findings
about an unintended `/clear` were bucketed that way. Prompts wait only at some moments, and the conversation alone can
usually be reopened, which would make it `high`.

Possible cover: `R-QHC43` in `CONTRACT/direct-agents.md` makes Farhelm's command the default "so typing the name and
pressing Enter" runs it. It says nothing about a bare slash.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
