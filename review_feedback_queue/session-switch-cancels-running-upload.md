# Opening another session cancels a file that is still uploading

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user drops a file on a session on a remote host, sees "Attaching report.pdf…", and opens another session while it
runs. The upload is cancelled at once, together with every file waiting behind it. Nothing says beforehand that leaving
stops it, and the user guide says that uploads run in the background.

A notice then says that attaching the file was interrupted and that Farhelm can't tell whether it went through. It does
not say that switching sessions was the cause, that no path was inserted, or that the file has to be attached again. The
user has to go back, drop the file again and stay there until it finishes.

## Details

`SessionPane::sync` (`crates/gui/farhelm-gui/src/session_pane.rs:544-570`) replaces the mounted terminals when the
selection changes. `park` (`:674-717`) keeps the old set only for a directly integrated agent whose `parks_on_switch()`
is true (`crates/gui/farhelm-gui/src/direct_agent/view.rs:2727`). That counts submitted prompts, retractions, answers
and notes about unsent prompts, and does not count uploads. The dropped view runs `Attachments::hand_over`
(`crates/gui/farhelm-gui/src/terminal/attachments.rs:1073`), which drops the running upload's task, and so its request,
and drains the queue. The files become an interrupted-upload notice, whose words are at
`crates/gui/farhelm-gui/src/notices.rs:156-159` and whose only action is Dismiss.

The terminal's own line for the same event says that no path was inserted (`attachments.rs`,
`INTERRUPTED_UNKNOWN_TEXT`); the notice leaves that out. The guide's sentence is in
`website/src/content/docs/docs/using/work-in-a-session.mdx:70`.

Other work survives the same switch: lifecycle actions (R-FYHV7), tunnel openings, and, in a chat that happens to have a
prompt on its way, uploads as well. So the outcome depends on something the user cannot see.

Fix: let an upload belong to the session in the window and finish after the switch, then type nothing into a terminal
the user left but keep the path or the chip for their return. In a chat, counting outstanding uploads in
`parks_on_switch` would be enough. At the least, say in the notice that nothing was inserted and that the file has to be
attached again.

To verify, hold an upload's answer, select another session, and see the request dropped and the notice posted. The test
`a_failure_and_a_cut_off_upload_outlive_their_terminal` already asserts that leaving cancels the request.

Confidence: confirmed from source. How often an upload lasts long enough to be hit was not measured; an ordinary
screenshot on a fast link usually finishes first. Suggested bucket: `high`, because switching sessions is the most
ordinary action in the app and it undoes something the user asked for. The original file is untouched and the user is
told, so `other` is defensible.

Possible cover: R-DYVZK (`CONTRACT/attachments.md`) specifies the notice for an upload cut off by leaving its session,
but gives no reason for cutting it off and does not call that accepted. R-WP6AH and R-254X4 accept only Quit
interrupting an upload. `plans/queue/files-arrive-whole.md` lets downloads finish after a switch and does not change
uploads. Losing a dictated recording this way, which could be `highest`, is covered by
`failed-voice-upload-loses-recording.md` and `plans/queue/keep-dictated-speech.md`; this item is about ordinary files.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.
