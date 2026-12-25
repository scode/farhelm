# A discarded draft stays ahead of newer prompts under Up

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You type "delete the old migrations", think better of it and press Ctrl+C. Later you send "list the migrations" and "run
the tests". You press Up to repeat the last one, and the editor shows "delete the old migrations". It does so every time
for as long as the session stays open, and each further discarded draft adds one more to step over. Anyone who presses
Up and Enter from habit sends the instruction they had decided against.

## Details

`history_entries` (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4826-4858`) builds the list from four groups, oldest
first: the prompts in the conversation, the kept drafts (`cleared`), the prompts waiting at the host, and those on their
way. A step starts at the last entry. Once a sent prompt reaches the conversation it belongs to the first group, so it
always comes before every kept draft.

Entries are only ever added to `cleared`, never dated or removed. Drafts set aside when a recalled prompt is edited, and
prompts handed back after a refusal or a dropped connection, land there too. One that was sent again since is still
offered ahead of newer prompts.

To verify: send a, type b, press Ctrl+C, send c and let it be delivered. The list is then a, c, b. A fix is to place
each kept entry by when it was kept, for example by the place the conversation had reached.

`plans/queue/keep-typed-messages.md` (held) moves this list so that it survives a session switch. As written it doesn't
change the order, and the problem would then last longer.

Confidence: confirmed from source.

Suggested bucket: `high`: a moderate problem on a common habit, with a chance of sending a discarded instruction to an
agent.

Possible cover: `R-F8PMQ` in `crates/gui/farhelm-gui/src/direct_agent/INTERNALS.md` describes the order right after
Ctrl+C. It neither mentions nor accepts old drafts ahead of newer prompts.

This came from the whole-product user-experience review at the commit above. It is source analysis only: nothing was
built or run. Line numbers are at that commit.
