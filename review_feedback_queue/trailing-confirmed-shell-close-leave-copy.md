# A confirmed shell close can leave a copy running with a filtered parked chat or a failed roster write

Reviewed commit: b2c4993933d92909af9b4c2f8bf3204fd8d9b16d

## TLDR

After a successful shell close with a missing or stale session listing, a pending file copy can still replace the
clipboard without a cancellation notice.

## Details

Review hosts-9/l3 at b2c4993933d92909af9b4c2f8bf3204fd8d9b16d (added the close cancellation contract and release
handler).

Narrowed after hosts-12/l3 corrected the ordinary ordering premise. R-6XCCZ orders available changes before the reply.
The mock at crates/gui/farhelm-gui/src/terminal/set/tests.rs:808-831 alone cannot establish a race on a successful cache
write. But crates/farhelm-helm/src/manager.rs:3029-3047,3113-3116 can fail the cached row write.
sessions.rs:1817-1832,6803-6813 logs that and returns success (R-TD4PH). With no intervening refresh the old tab
survives. In crates/gui/farhelm-gui/src/terminal, set.rs:3568-3579,1902-1933 then hides the tab without disposing it.
attached.rs:2018-2034 leaves its copy alive. The release hook at :661 cannot cancel until the tab goes.
files/copy.rs:271-280,303-345 lets the session-scoped read write if no newer Farhelm copy intervened. R-NY7J3 names tab
close as cancellation. Trace a failed cache edit followed by close success and read completion before refresh.
set/tests.rs:1854-1865 only pushes removal. End the copy on confirmed close as well via the single-take logic at
files/copy.rs:220-231. Additional route after cross-checking hosts-12/l3: A direct chat with pending submitted work
keeps the whole shell set through a sidebar switch (session_pane.rs:915-960, R-CZFGC). Start a shell copy, request close
and switch before the reply under a filter excluding that session. Only the open session is supplied outside the query
(store/CONTRACT.md R-3WZXD). A missing filtered row is not removal evidence at session_pane.rs:382-397,972-976.
terminal/set.rs:2047-2053 then retains the tab, and :3568-3579 still omits cancellation. This requires the whole set to
be protected through completion, unlike hosts-12/l3. The read can finish even with a successful cache write.

Suggested bucket: other, rare clipboard change and missed notice, originals intact. Confidence: confirmed by source
conditional on retained set with no updated roster. No execution.

Possible coverage: R-TD4PH permits the cache failure but does not require ignoring direct confirmation. hosts-12/l3
involves a UI-session upload queue that outlives its tab. This read belongs to a retained terminal and needs separate
cancellation.
