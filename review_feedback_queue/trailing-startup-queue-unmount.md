# Switching sessions loses submitted prompts during startup

Reviewed commit: 9b2ddc5f806ac2aa203bef3df570abd5d210a0cf

## TLDR

Switching sessions before the agent is ready can silently lose prompts you submitted.

## Details

Recorded in `highest`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `ready/r13`, log line 106, reviewed `9b2ddc5f806ac2aa203bef3df570abd5d210a0cf`.

Location — `crates/gui/farhelm-gui/src/direct_agent/view.rs:1312-1324,1459-1467`

TLDR A long prompt submitted during ACP startup silently disappears if the user selects another session before the agent
is ready.

Details: crates/gui/farhelm-gui/src/direct_agent/view.rs:1459-1467 clears the editor and file chips and saves the empty
draft. The new readiness gate (:1312-1324,1361-1379) holds this submitted work solely in the view (:556), leaving no
supervisor copy. session_pane.rs:507-517 replaces the mounted terminal set on selection change. Returning constructs a
new set (:342-355,416) and terminal/set.rs:1209-1228 makes a new DirectAgentView. Its queue is empty (:706), its editor
restores only the draft (:1778-1789,2835), and even prompt history (:1716-1721) takes those entries from this same lost
queue. Tip f677bd92fbe8e8a2e05117c293808c31e9ce5f61 view.rs:576,737,1373,1550,2957 unchanged in effect. This contradicts
R-ATSYP CONTRACT/direct-agents.md:160-162 “the waiting prompts go in order once it is ready” and
website/src/content/docs/docs/using/work-in-a-session.mdx:233-236. Keep never-dispatched work independently of the view,
keyed to UI session, target and run, with explicit recovery if the run changes.

Check the real pane's selection switch, not just hiding a still-owned harness view as tests.rs does.

Bucket highest, confirmed by source, no runtime observation. A short entry can be recreated, but arbitrary long
submitted instructions can be lost with no copy. File references disappear, not the files.

possible_cover R-F8PMQ covers drafts only. proposed_drop false. Synthesis at pinned tip:
session_pane.rs:304-315,441-443,494-517 observes selection and replaces the sole Mounted.set. :389-416 creates a new
set, then terminal/set.rs:1209-1228 makes a fresh surface. This differs from switching shell tabs within a set
(terminal/set.rs:19-22,996). direct_agent/view.rs:576,737,1369-1378,1539-1551,1812-1819,1874-1886 has no queue outside
that surface. INTERNALS.md:404-410 R-F8PMQ preserves only the editor draft and chips. A selection change after the queue
was drawn and well before Ready suffices. No Escape or /clear discard per CONTRACT/direct-agents.md:160-167, no prompt
confirmation or sub-second input required. Related link l5 shares the unmount but concerns different state. Confirmed
source, highest unchanged. The phrase “shell tab or another session in front” in GUI INTERNALS.md R-Q76YA:177-179 (tip
:207-209) predates the patch (002ce5d86db1965e902ad4f68eaa96cd4bb50438:137-138). It describes receipt while a view is
retained, and cannot guarantee preservation on a selection change that replaces the mounted set. No separate
documentation finding or proposed drop. Interface check against slash/l54 at pinned tip: the same selection switch
replaces the mount at session_pane.rs:507-517. In l54 the draft kept by view.rs:1982-1986 can diverge from the text
shown by Down at :1836-1854. Here even a fully correct editor draft at :1876-1886,2957-2960 is empty after :1539-1542
and excludes the accepted prompt in :1550. No history walk, setting or slash command is involved. A fix to refresh the
draft for l54 would leave this queue loss intact.
