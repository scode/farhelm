# The microphone error stays on screen after the retry has worked

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user picks another microphone while Farhelm is saving a different setting. A red banner says "Couldn't change the
microphone. Another operation was in progress. Try again." They try again and it works, but the banner stays, as if the
second try had failed too. It goes only when they dismiss it.

## Details

`picker_error` posts a window notice (`crates/gui/farhelm-gui/src/voice/overlay.rs:541-551`). The menu has closed by
then, so the banner is the only feedback. When a later save succeeds, `save` calls `controller::switch`
(`overlay.rs:573`, `voice/controller.rs:596-627`), which withdraws nothing. The voice code already withdraws its notice
about a lost microphone once that is settled (`controller.rs:730`).

To verify, refuse one preference save and accept the next in the voice tests, then read the posted notices. A fix keeps
the last picker notice and withdraws it when a later choice is saved or a new one is made.

Confidence: confirmed from source. Suggested bucket: `other`: one extra click and some doubt.

Possible cover: none found.

This came from the whole-product user-experience review. It rests on reading the source and the rules; nothing was built
or run. Main at `f3cacd97a` still behaves this way.
