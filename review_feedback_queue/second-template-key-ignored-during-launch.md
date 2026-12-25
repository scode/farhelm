# A second template shortcut pressed during a launch is ignored, and stops the first session from opening

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who wants two sessions presses the shortcut for template 1 and then the one for template 2. The first launch is
still under way, which takes a second or two on a remote host and minutes for a new sandbox or container. The second
press does nothing: no message, no sound, no queue. It also counts as the user having moved on, so when the first
session is ready it is not opened; it only appears in the list with a short report. The user expected two sessions and
to be in one of them.

## Details

`on_page` (`crates/gui/farhelm-gui/src/templates/dispatch.rs:400-404`) needs `quick_launch_available`
(`crates/gui/farhelm-gui/src/launcher/entry.rs:88`), which is false while a launch is held. `dispatch` then falls
through without a word. An accepted create for a sandbox or container keeps the launch held until its run ends (module
docs of `crates/gui/farhelm-gui/src/launcher/launch.rs`). The test at
`crates/gui/farhelm-gui/src/templates/dispatch_tests.rs:385-441` pins that the second press sends nothing and that the
first session is not selected. The progress pill appears after two seconds and does not mention the ignored press.

Fix: say that the press was refused, for example "Still starting web. Try again when it has started", and do not count a
refused shortcut as moving on. Queueing the second launch would be better still. Verify with a create held open and a
second number key pressed.

Confidence: confirmed from source, not run. Suggested bucket: high; two shortcuts in a row is an ordinary use of
numbered templates, and the result is a missing session with no explanation.

Possible cover: R-Y78T9 says the shortcut is consumed during a launch, R-QC80N that it is "taken without effect", and
R-ATB8Q that a session is selected only if no key was pressed. They specify this without a reason and do not mention the
silence. Related items: `switcher-launch-rows-silent-while-launcher-busy.md` for the quick switcher's rows, and
`refused-sequence-typing-reaches-agent.md` for the sequence shortcut.

Source: the whole-product user-experience review of the commit above; source analysis only.
