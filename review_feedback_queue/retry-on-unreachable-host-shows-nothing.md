# Take over gives no feedback when the host becomes unreachable

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

If the host goes offline just as the user chooses Take over, the user cannot tell whether Farhelm is still trying to
connect. The host can stay silent for the whole series of attempts.

## Details

Suggested bucket: `high`. A user waiting to take control of the host has no way to tell whether the press registered.

The host menu's Retry and the session card's Try now share progress for an explicit retry. Take over is a separate
operation. The host can still appear to belong to another Farhelm while the helm tries to reach it. See the takeover
path in `crates/farhelm-helm/src/manager.rs` and the actions that show progress in
`crates/gui/farhelm-gui/src/hosts/progress.rs`.

Show when Take over is trying to connect and when the attempt ends. Keep the last known owner visible until the host
answers.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source.
