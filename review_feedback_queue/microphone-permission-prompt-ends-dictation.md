# Allowing the microphone during the first dictation ends it with no word, or with a misleading one

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A new user holds the dictation key and starts talking. macOS asks whether Farhelm may use the microphone. To click Allow
they have to let go of the key. Then one of two things happens. Either the recording pill has gone and nothing is said,
or Farhelm says "No audio recorded. Wait for Listening before speaking." for eight seconds.

Neither tells them that access is now granted and that they should hold the key again. The first attempt at dictation
looks broken, or looks like their own mistake. If they chose Don't Allow and the pill has gone, they get no advice until
they try again.

## Details

`authorize` (`crates/farhelm-desktop/src/voice.rs:252-303`) asks macOS on the first start and waits for the answer.

If the prompt makes the window inactive, `focus.rs:717-722` calls `voice_blur`, `blur` cancels every capture that is not
hands-free (`crates/gui/farhelm-gui/src/voice/controller.rs:507-511`), and `discard` posts nothing for a healthy session
(`controller.rs:521-565`).

If the window stays active, letting go of the key after 300 ms sends. `authorize` returns as soon as the capture is
stopping, `record` returns an empty segment, and `event` shows "No audio recorded" (`controller.rs:902-908`), possibly
while the question is still on screen. A later grant cannot start a recording, which is deliberate.

UNVERIFIED PREMISE: which of the two happens. That depends on whether the macOS prompt deactivates the window. A first
hold on a Mac with the permission reset would settle it. Whether macOS forgets the permission after an update, which
would make this recur, is also unverified.

Fix: remember that this capture was waiting for permission. When it ends that way, say "Microphone access granted. Hold
the key again to dictate." after a grant, and give the existing System Settings advice after a refusal.

Related: `trailing-macos-modifier-dedup-drops-post-focus-press.md`. After the same prompt, the next press of the key may
be ignored as well, so a user may need a third attempt.

Confidence: confirmed from source for both outcomes; the premise above decides which one a user sees. Suggested bucket:
`other`, `high` if it turns out to recur after updates.

Possible cover: R-2P4J5 (`CONTRACT/voice-dictation.md`) says that losing activation during a hold cancels and that late
permission cannot revive a capture. R-EF4P7 asks to "Report permission and capture failures with a concrete next step."
Neither accepts the silence. The plan `keep-dictated-speech` leaves a stop before any sound "handled as today".

It came from the whole-product user-experience review, by reading the source. Nothing was run.
