# A conversation drawn under the reconnect card counts as seen for a /clear click

Reviewed commit: 02a74e952997cc98d1e886eb6f45f1ea7fd79321

## TLDR

After a reconnect, the updated conversation can first be drawn behind the dark reconnect card. Farhelm counts that as
the user having seen it, so a click on /clear in the slash menu just as the card goes away clears the conversation and
discards its waiting prompts before the user has seen it uncovered.

## Details

Bucket: `highest`. The reviewer set this aside because the letter of `R-51AQN` is met and it took the scrim for a light
tint. The independent drop check disagreed (`DR6`): the scrim is `0x000000d1` (`theme.rs:328,424`), about 82% black,
with a card up to 672 px wide over it. `went_live` (`direct_agent/view.rs:3080`) also treats that card as hiding a
permission request. `R-51AQN` says a click must not run over a conversation the user has not seen yet. Whether a covered
frame counts as seen is the maintainer's call; if it does, there is nothing to fix.

From the trailing review of `b0f6112436cd59e7108ffe899fa2f1cc6779ddaf..02a74e952997cc98d1e886eb6f45f1ea7fd79321` (run
`c4aca11f-bdb8-4d1e-ba5f-a172f866535f`, Claude Code `claude -p`, `claude-opus-5-6` at medium effort under
`persistent-review`). Reviewer record `slash-menu/c2` (findings log line 6); location:
`crates/gui/farhelm-gui/src/direct_agent/slash.rs:1733`. Source and contract analysis only.

The connection count rises when the snapshot is applied (view.rs, the snapshot branch of the stream output handler),
while the view goes live only at the end of the catch-up. If the two arrive in separate updates, a frame can be shown in
between with the new connection's transcript under the reconnect scrim and card. Slash::shown_over then holds, so a
click right after going live is accepted before a frame without the card is shown. Set aside: R-51AQN asks that 'the
frame last shown must have been drawn over the transcript of the attachment the click would act on', which that frame
was, and the scrim is a background tint with a centered card (terminal/chrome.rs:252-323), so most of the transcript
shows through. A click before going live is refused as not connected. By source only. The consequence would be an early
/clear, so it could be in the highest bucket only if the card were taken to hide the conversation; the rule's text is
met as written.
