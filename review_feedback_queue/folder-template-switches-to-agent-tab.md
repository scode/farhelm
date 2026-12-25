# A template saved with only a folder also stores the open tab, without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user is on the launcher's Agent tab, picks a folder, and saves a template with only the folder ticked. They have
another template that holds a command, and combine the two: command first, folder second. Nothing starts. New opens on
the Agent tab and says required fields are missing. Their command is out of sight on the Command tab.

The folder template also stored the tab that was open, which the panel's list of what to include never mentioned. In the
other order the same two templates launch. Applying the folder template to an open launcher on the Command tab moves the
user to the Agent tab as well.

## Details

Confidence: confirmed from source.

`Candidate::selected` (`crates/gui/farhelm-gui/src/templates/save.rs:173-187`) keeps the launch kind whatever is ticked,
and `templates/save_panel.rs` lists only the fields. Applying a template sets the kind first
(`crates/farhelm-proto/src/launcher.rs:978-982`), and whether a sequence can launch is judged on the final tab
(`launcher.rs:441-483`). `implied_kind` (`launcher.rs:518-530`) already treats a location or a name as needing no kind.
The banner is at `templates/dispatch.rs:372-374`.

What softens it: saving opens the template editor, whose "Switches launcher to" row shows Agent. The documentation
recommends Don't switch for templates that hold only a location.

Fix: store no kind when everything ticked implies none, or show the tab as an entry in the list. The banner could also
say that the last template switched to the Agent tab.

Bucket: `other`. The command is kept, and the template can be corrected in the editor.

Coverage: `R-0ZDVS` says a saved template includes "always the active launch kind". It gives no reason and does not
mention this effect. Storing no kind would need a change to that rule; listing the tab would not.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
