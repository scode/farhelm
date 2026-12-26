# The launcher cuts a recent setup's flags and wrapper prefix without showing that there is more

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user moves to a recent setup with the arrow keys. The area below the list shows exactly what it will run: its custom
permission flags and the wrapper command in front of the agent. With a long flag list the wrapper lies below the visible
part. Nothing shows that there is more or that Page Down reveals it, and the next Enter launches the setup.

## Details

`recent_permission_footer` (crates/gui/farhelm-gui/src/launcher/view/search.rs:1263) puts the flags first and the
wrapper after them in one scrolling area limited to `MAX_RECENT_FLAGS_HEIGHT`, 140 pixels
(crates/gui/farhelm-gui/src/launcher/view/search.rs:109 and 1331). Its own comment says "the footer shows no overflow
cue" (crates/gui/farhelm-gui/src/launcher/view/search.rs:1298). Page Up and Page Down scroll it from the command box,
and no text on screen says so. The row itself shows the start of a wrapper, cut at 144 pixels, so its presence is
usually hinted at.

To verify, highlight a recent setup whose flags need more than about eight lines and which has a wrapper prefix.

A fix would add a fade at the cut edge or a line such as "Page Down for more" when the content overflows.

Confidence: confirmed from source. Bucket: `other`; it needs long values. R-BW6CV specifies the Page Up and Page Down
scrolling and does not mention the missing cue. Possible filter for triage: `review_feedback_queue/FILTER.md`, "Dialog
explanations out of view but reachable by scrolling". It was not applied because this area shows what Enter is about to
run, and the user has no sign that part of it is missing. This finding came from the whole-product user-experience
review and was read from source, not run.
