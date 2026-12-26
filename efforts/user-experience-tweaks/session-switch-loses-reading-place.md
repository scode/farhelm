# Looking at another session loses your place in the conversation

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You are checking what an agent did. You scroll up, open its work and expand a long output. Another session asks for
approval, so you click it, answer and come back. The conversation is at its newest line with everything closed. You have
to find the place again and open three levels again. Nothing marks which replies arrived meanwhile. Your half-written
prompt is kept, so the rest feels like a mistake. If a prompt happened to be on its way when you switched, the place is
kept.

## Details

On a switch the session pane drops the old session's view unless it holds submitted work or a note about an unsent
prompt (`crates/gui/farhelm-gui/src/session_pane.rs:675-717`). Coming back makes a new view that starts empty, follows
new output and has seen nothing (`crates/gui/farhelm-gui/src/direct_agent/view.rs:2450` and `2493-2494`), so it opens at
the bottom and shows no count of new lines. What the user opened lives in the transcript model
(`transcript.rs:438-451`), which goes with the view. The draft and form answers are stored apart and survive.

Verify by reading those places. `a_remounted_view_opens_on_the_kept_draft` (`tests.rs:11227`) pins the draft alone. Fix:
keep the first visible row, the fold choices and the last seen row per session beside the draft, for as long as the app
runs.

Suggested bucket: `high`. Moving between sessions is what the app is for, and reviewing long conversations is common.
Nothing but effort is lost, so `other` can be argued. Confidence: confirmed from source. Whether a terminal session
keeps its scroll position was not compared.

Possible cover: R-W4Y0S says of fold choices "Nothing here outlives the view", without a reason or an acceptance.
R-Q76YA covers following within one view. `reattach-shows-less-history` from the same review shares the trigger, but
there the text itself is missing.

This came from the whole-product user-experience review of the reviewed commit. It rests on reading source and spec;
nothing was run. The code concerned is unchanged on main at `f3cacd97a`.
