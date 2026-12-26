# After a quick launch, an unexplained "Rename session" dialog takes what the user types

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user quick launches a template to get an agent fast. The session opens, and on top of it a dialog headed "Rename
session" appears with the generated name selected. The user expected the agent's prompt, types "fix the login test" and
presses Enter. The text becomes the session's name and the agent receives nothing. A user who does notice the dialog
sees a rename they never asked for, with a Cancel button, and may wonder whether Cancel stops the launch. The dialog
does not say that the session has started, that naming it is optional, or that a setting turns this step off.

## Details

`open_naming` (`crates/gui/farhelm-gui/src/session_list/rename.rs:118-192`) opens the ordinary rename editor with an
internal flag. The drawing code ignores the flag: the heading is "Rename session" (`:533`), the help is "New title for
this session. Press Enter to save." and the other button is "Cancel: keep the current title" (`:557`). The preference
"Name sessions on quick launch" is on by default and is explained only in Settings and in the user documentation.

Fix: in this mode use a heading and a line such as "Session started. Name it, or press Enter to keep this name", and
mention the setting. Verify by quick launching a marked template with default settings.

Confidence: confirmed from source for the words and the focus, not run. That users type their first message into it is a
judgment. Suggested bucket: other; the dialog is visible and the name can be changed again, but every new quick-launch
user meets it. Possible cover: R-GSGD4 specifies that the name is focused and selected and that the terminal takes no
input meanwhile; it does not discuss the missing explanation. `naming-dialog-loses-selection-on-rename.md` is a
different defect of the same dialog.

Source: the whole-product user-experience review of the commit above; source analysis only.
