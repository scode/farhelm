# The microphone button below a session does not start dictation or say how to

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A Mac user sees a microphone button in the bar below every session and clicks it to dictate. It opens a list of input
devices. They pick one, the list closes, and nothing records. The hover text says "Choose microphone". Dictation starts
only with a key, by default Right Option, and neither the button nor its menu mentions that. The user concludes that
dictation is broken or never finds it.

Someone who works with the mouse, or who cannot comfortably hold a modifier key, has no other control that starts a
recording.

## Details

The details bar draws `Picker(None)` on macOS (`crates/gui/farhelm-gui/src/session_pane/details.rs:438-440`). Its name
and hover help are "Choose microphone" (`voice/overlay.rs:382-405`), and `open_menu` lists only "System Default" and the
devices (`overlay.rs:466-545`). A recording starts only from the keyboard paths, `controller::press` and
`controller::press_modifier` in `actions.rs:879` and `:954`. The key is named in Keyboard shortcuts and in Settings,
General, Voice.

Fix, smallest first: name the current key in the hover text and at the top of the menu, for example "Hold Right Option
to dictate". Better, let the menu or the button start a hands-free recording, with the device list beside it. A button
that starts recording needs the same target checks as the key. Its click also takes focus from the terminal, while
`press_shortcut` requires the terminal or the editor to have it (`voice/controller.rs:404`).

Confidence: confirmed from source. How people read the icon is a judgment. Suggested bucket: `other`; the key is
documented in two places in the app. One reviewer suggested `high`, because this button is the only visible sign of the
feature.

Possible cover: R-PPJJJ (`CONTRACT/voice-dictation.md`) calls it "the compact button in the session details bar" for
choosing an input, and R-6VHWT names only the shortcut for starting. Neither gives a reason against a visible way to
start or accepts that the button does not mention the key.

It came from the whole-product user-experience review, by reading the source. Nothing was run.
