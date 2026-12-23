# GPUI frame-source patch: the blind typing test on a ProMotion display

NOTE: Historical artifact, written 2026-12-23, the day of the test. It records one person's blind comparison and the
decision that followed. It is not a latency measurement: nobody timed key presses on this machine.

## The question

Farhelm carried a patch to its vendored GPUI (`frame-source`) that kept the older `CVDisplayLink` frame timer on macOS
14 and later. It dated from the `gpui-pre` 0.3.12 snapshots, whose newer timer made typing more than 20 ms slower. The
standalone `gpui` 0.3.0 that Farhelm was moving to paces windows with `CADisplayLink` instead. On a 60 Hz virtual Mac, typing measured about the same with and without the patch, so the plan was to drop it. Two things were
still open, because no 120 Hz display had been tried:

- Does typing feel worse without the patch?
- Does the window freeze? GPUI 0.3.0 can block the main thread for up to about a second after slow frames. That was
  reported upstream at 120 Hz and never showed up on the 60 Hz Mac.

## The setup

The machine was a MacBook Pro (Mac17,12) with an Apple M5 Pro and macOS 27.3. The built-in display was set to ProMotion,
Low Power Mode was off, and the charger was connected.

Both builds had GPUI 0.3.0 and the same app code. One was the head of PR 6053 (`b9f949f83ca6`, with the patch), the other
the head of PR 6054 (`041d3fff3afe`, without it). A script labelled them 1 and 2 in random order and kept the order
hidden until the verdict was in. The maintainer typed in each build twice, in the order 1, 2, 1, 2: first at a quiet
prompt, then while a program printed steadily above the line being typed.

An agent took two measurements per round during the output. CPU came from `top` over 20 seconds. Waiting for the screen
came from a 20-second `sample` profile: the share of the main thread's samples inside `CAMetalLayer nextDrawable`, which
is where the freeze would happen.

## The result

Build 1 turned out to be the one with the patch.

| Round | Build             | Quiet typing                            | Typing during output                                     | CPU   | Waiting for the screen |
| ----- | ----------------- | --------------------------------------- | -------------------------------------------------------- | ----- | ---------------------- |
| 1     | 1 (with patch)    | "everything felt fast and smooth"       | same answer                                              | 27.1% | 1.4%                   |
| 2     | 2 (without patch) | "it felt similar"                       | "might have felt a little slower"                        | 26.3% | 0.3%                   |
| 3     | 1 (with patch)    | "everything seemed fine"                | "smooth still"; faster than build 2 "if I had to pick one" | 26.7% | 1.5%                   |
| 4     | 2 (without patch) | "all smooth, no particular issues"      | the "slower of the two", "if I had to pick"              | 25.2% | 0.3%                   |

The verdict before the reveal was build 1, with little confidence: "slightly faster, but again, low signal", and "it's so
close. I could just be inventing it". No freeze was reported in either build.

## How far to trust it

- The preference pointed the same way in both passes, but the labels stayed the same, so the second pass is not
  independent of the first. Picking the patched build by luck is a coin flip.
- The absence of a freeze is weak evidence. Resizing, opening Settings and switching apps were meant to provoke one.
  Resizing was done in round 3, skipped in round 1 and not confirmed in the others. Switching apps was confirmed only in
  round 1, and opening Settings in no round.
- The waiting share is an average. It does not say how long the longest wait was.
- In round 4 the script could not find the main thread in the profile, because `sample` had labelled it `main` instead of
  `com.apple.main-thread`. The figure comes from the saved profile with that label accepted, and the CPU figure from a
  separate reading shortly after. The same calculation reproduced the other three rounds.

## The decision

The maintainer decided to drop the patch. The possible gain in typing was too small to be sure of. Keeping it meant
carrying it through every GPUI upgrade, more idle CPU (0.2-0.4% instead of 0.04% on the 60 Hz Mac), and more waiting for
the screen. The patch did not appear to protect against the freeze either, since the same `nextDrawable` call is there
with and without it. Upstream moved that call off the main thread in commit `9fa0bf8e`, after 0.3.0.

An automated latency run at 120 Hz was offered and not done. If typing on a ProMotion display is ever in doubt again,
that is the missing number. The 60 Hz measurements are in `vendor/README.md`, "The dropped frame-source layer", as of
this date.
