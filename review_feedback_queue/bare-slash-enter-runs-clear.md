# Typing /c and Enter runs /clear at once

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You have worked with an Antigravity (Farhelm) agent for an hour. You type `/c` on the way to the agent's own `/compact`
and press Enter. The highlighted row was Farhelm's `/clear`, so Farhelm starts a new conversation at once. The screen
empties, the agent no longer knows the task, and nothing says how to get the old conversation back.

## Details

`entries` puts Farhelm's commands before the agent's and matches by prefix, and `default_highlight` falls back to the
first row (`crates/gui/farhelm-gui/src/direct_agent/slash.rs:427-449`). Enter runs the highlighted row, and `run_slash`
sends the command without a question (`crates/gui/farhelm-gui/src/direct_agent/view.rs:5300-5387`). On an idle agent the
host then starts an empty transcript.

The finding first covered a bare `/` too. That part is fixed: the menu now lists `/model` first and highlights it, so
Enter on a bare slash opens the list of models (`R-51AQN`). It also said that waiting prompts are deleted. That part is
fixed: `/clear` now refuses while the agent is busy or prompts wait, and changes nothing then (`R-BWGME`).

The old conversation can usually be reopened by someone who knows how: the Antigravity page of the docs describes
listing conversations on the host and pasting an ID into the launcher. Nothing in the app says so, and it was not
checked that the list includes a conversation opened this way.

The maintainer has ruled out a menu that needs Enter twice ("No two-Enter slash menu" in
`efforts/direct-agent-slash-and-clear.md`). That leaves highlighting `/clear` only once its name is typed far enough to
mean it.

Confidence: confirmed from source.

Bucket: `high`. It was `highest` for the written prompts that one ordinary key deleted for good, which no longer
happens. The conversation can usually be reopened.

Possible cover: `R-QHC43` in `CONTRACT/direct-agents.md` makes Farhelm's command the default "so typing the name and
pressing Enter" runs it.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
