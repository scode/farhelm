# Mute does not say that a waiting session can still ring and alert the phone

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In the evening the user mutes a busy session "Until tomorrow morning". At night its agent asks a question, the computer
chimes and the phone rings. The menu's only explanation was "Don't mark routine activity as unread or bump this session
to the top". Letting a question through may well be right, but the user learns it by being woken, or by finding one
sentence on the website.

## Details

The menu item's help and description are at `crates/gui/farhelm-gui/src/session_list/menu.rs:1369-1373`. The duration
items say only when the mute ends. The mute's effect on sounds is limited to the turn-finished sound (`sounds/rules.rs`,
pinned by `mute_consumes_the_turn_finished_sound_only`), and the ntfy sender does not consult it. The guide
`using/session-list` says that a muted session that asks a question "plays its waiting sound and alert".

A fix adds to the description, for example "Questions still sound and alert". Whether a mute should also hold back
alerts is a product question for triage. Quiet hours lower alerts for every session, so they are no substitute.

Confidence: confirmed from source. Suggested bucket: `other`, because one sentence repairs it.

Possible cover: R-A6A1B (`CONTRACT/session-status-row.md`) specifies what a mute silences, without a reason, and does
not address what the menu says. `quiet-hours-do-not-silence-sounds` from this review is the matching gap in Settings.

This came from the whole-product user-experience review. It rests on reading the source and the rules; nothing was built
or run. Main at `f3cacd97a` still behaves this way.
