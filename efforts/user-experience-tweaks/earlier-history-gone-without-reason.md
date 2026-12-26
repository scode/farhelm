# "Earlier transcript not shown" doesn't say that the text is gone, or why

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You have worked with one agent for days and scroll up for a decision made on the first day. At the top is a dim line,
"Earlier transcript not shown". It sounds as if something were folded or not loaded yet. You click it, scroll again and
look for a setting. Nothing helps, because Farhelm has dropped that part to stay within a size limit it never mentions
in the app. Long command output and diffs count toward the limit, so a busy session reaches it sooner.

## Details

The line is an ordinary dim row with no control and no help
(`crates/gui/farhelm-gui/src/direct_agent/transcript.rs:2012-2018`). The app drops its oldest items past 8,192 items or
2 MiB, and the host drops its stored transcript at the same bound
(`crates/farhelm-supervisor/src/direct_agent/transcript.rs:57-60` and `trim`, 817). After that no copy that Farhelm
holds can bring the text back. `tests.rs:12249-12290` pins the row.

Fix: say what happened, for example "Older messages were removed to keep this conversation within its size limit". A
larger fix keeps the text on the host's disk and loads it on request, or offers it as a file.

Suggested bucket: `other`, as a matter of wording and a missing way back. The text lost is a record of the conversation,
so `highest` was considered. The agent keeps its own conversation, the files are not touched, and the spec limits this
history on purpose. Confidence: confirmed from source.

Possible cover: R-9AFFA and R-PS4ZX set the bound, and R-PS4ZX calls the oldest transcript "only display history".
Neither addresses what the user is told. The Antigravity page on the website says very long sessions can trim older
output. When the host still holds the text, see `reattach-shows-less-history` from the same review.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
