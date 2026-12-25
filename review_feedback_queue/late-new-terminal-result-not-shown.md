# A terminal tab that opens or fails after 20 seconds leaves an untrue error and no result

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user opens a terminal tab on a very slow host. After 20 seconds a red line says that the host did not answer in time
and that the request is still being carried out. If the tab then opens, it appears in the row without being shown, and
the red line goes on saying that the request is still running. If it fails instead, the user is never told: the reason
goes only to a log file, and they wait for a tab that will not come. A user who presses + again meanwhile can get two
tabs.

## Details

Bucket: `other`. It needs an open that takes over 20 seconds, nothing is lost, and the user can try again.

Location: `crates/farhelm-helm/src/sessions.rs:5483-5512`. `open_tab` answers through `await_host_reply` (`:4021`),
which after `HOST_REPLY_BOUND` (20 seconds, `:3961`) replies with a timeout and hands the running work to
`log_late_failure` (`:4059`). That function only writes a warning to the helm's log. `close_tab` (`:5517`) does the
same, so a late failure of a close is lost too, and its line under the strip keeps saying that the request is still
being carried out.

A real failure often comes too late. The supervisor gives a tab's helper process up to 20 seconds to start
(`SPAWN_DEADLINE`, `crates/farhelm-supervisor/src/hosts/spawn.rs:72`) and then cleans up, so when that limit is reached
the helm has already answered.

In the app, the completion of `TerminalSet::open_tab` (`crates/gui/farhelm-gui/src/terminal/set.rs:2674`) returns early
for anything but success, so the late tab is listed and never chosen. The timeout has settled the request, so + works
again and a second press sends a second open. The red line sits in the session's one failure slot, which is cleared only
when the session's next operation starts (`session_list/outcome.rs`, module docs; `operations.rs`, `admit`). It has no
dismiss control.

How to verify: read the functions above. `a_late_tab_after_a_timeout_keeps_its_close_disarmed` in
`terminal/set/tests.rs` covers the late tab's close button and says nothing about the line.

Fix: when a tab nobody has claimed is listed after a timed-out open, clear the line and show the tab if the user has not
moved on. Keep a late failure where the user sees it. The plan `deletes-finish-or-say-why` builds exactly that for a
late failure of Delete and Replace, from `late-delete-replace-failure-only-logged.md`, and names no other action.

Possible cover: R-JEEEJ bounds the reply for a list of actions that does not include tabs, and it does not accept losing
the result. R-2N1JJ accepts that a slow host makes work slow, not that its result goes missing. The filter for rare,
self-correcting glitches does not match, because a slow host is not a narrow window and the untrue line stays.

Confidence: confirmed from source, not executed. The second tab after another press follows from the source and was not
observed. From the whole-product user-experience review.
