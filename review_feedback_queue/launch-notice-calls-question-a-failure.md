# The "Session didn't start" banner also announces a question and a refused restart

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user launches a session and carries on elsewhere. If the launch then needs attention, a banner says "Session didn't
start. Open the session launcher to see why". The same words appear when nothing failed and the host only asks whether
to start without approval prompts. They also appear when a Restart with was refused and the agent is still running, so
the user thinks their session is down. The banner never names a session, so someone with several cannot tell which one
it is about.

## Details

`Notice::LaunchNotStarted` carries no data and its text is fixed (`crates/gui/farhelm-gui/src/notices.rs:28-33` and
`:71-75`). `launcher/launch.rs` posts it in three situations. `settle` passes it for `HelmMarker::YoloConfirmation`
(about lines 834-855), under a comment that says "not a failure but a follow-up question". `refused` passes it for every
refusal that is not a timeout, whether the work was a launch, a Replace or a Restart. `reveal_prepared` (`:343-363`)
passes it for a quick launch that needs more choices or asks about a billed sandbox. The banner's button help also says
"to see why it didn't start" (`main_view.rs`).

For a refused Restart with, the session's row shows the reason. For the question, the row's line is deliberately
cleared, so the banner is the only sign. R-19H3A has an invalid edit refused before anything is stopped.

Fix: give the notice the kind of work and the session's name. Examples are "Couldn't restart "x"" and ""x" needs an
answer before it can start".

To verify, answer a create with the YOLO marker after the user has moved on and read the banner.

Confidence: confirmed from source. Suggested bucket: `other`; opening the launcher shows the real state.

Possible cover: R-1ZYR9 and R-JEQ5E say that a notice offers a failed or questioned launch, not what it says. Pull
request 6178, from the plan `menus-act-on-what-you-chose`, left naming the session in the notice out of scope. Since
then several forms can wait behind one banner, which opens the newest, so its missing name matters more. The plan
`launch-answers-tell-the-truth` adds a separate notice for a replacement that started and changes this code, so do this
after it.

Found by the whole-product user-experience review. Source reading only; nothing was run.
