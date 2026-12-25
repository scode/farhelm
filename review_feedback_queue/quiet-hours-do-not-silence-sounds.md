# Looking for "mute" or "do not disturb" in Settings leads only to phone alerts, not to the sounds

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Several agents run while the user is on a call, and the computer chimes each time one asks something. They open
Settings, search for "mute" or "do not disturb", find only Quiet hours, turn it on and set it to Off. The next night the
computer chimes again. Quiet hours applies only to alerts sent to the phone, and its text does not mention the
computer's sounds. What they needed were the Sounds switches, turned off one by one and on again later.

## Details

The search words for sounds are only "sound bell" (`crates/gui/farhelm-gui/src/settings/search.rs`, about 213), while
"schedule night silent mute do not disturb" belongs to the Quiet hours controls (82 and about 225). `QUIET_NOTE`
(`crates/gui/farhelm-gui/src/settings/ntfy.rs:143`) says that alerts are silenced when set to Off. Nothing in
`sounds/rules.rs` consults quiet hours, and there is no single switch for all sounds.

On macOS the player makes each sound itself through `NSSound` (`crates/farhelm-desktop/src/sound.rs`, about 66) instead
of attaching it to a system notification, which is what a Focus holds back. So the sounds probably play during Do Not
Disturb too.

Fix: make the Sounds group findable by "mute", "silent" and "do not disturb", and say in the quiet hours note that it
does not affect sounds. Applying quiet hours to the sounds, or one switch for all of them, would go further.

Confidence: confirmed from source for the search words, the note and the player. That the sounds play during a Focus is
likely, from how macOS generally behaves, and was not observed. Suggested bucket: `other`: an annoyance with a
workaround.

Possible cover: none. R-5SAXR, R-EPBN2 and R-ZWP0Q (`CONTRACT/notifications-alerts.md`) specify the switches and quiet
hours for ntfy, and do not discuss this.

This came from the whole-product user-experience review of Farhelm at the reviewed commit, which read source,
specification and docs and ran nothing. Current main at the time of recording still has it.
