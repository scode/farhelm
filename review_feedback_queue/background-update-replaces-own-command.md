# Automatic updates move the user's own farhelm command aside without telling them

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who replaced the farhelm command with a script of their own finds one day that typing farhelm runs something
else. An automatic update renamed their file and put Farhelm's own link in its place. The app shows only the usual
update mark. If they put their script back, the next automatic update takes it away again and leaves another renamed
copy behind.

## Details

`run` calls `place_link` for every install, whoever started it
(`crates/farhelm-supervisor/src/installation/install.rs:353`). `place_link` (`:1092-1155`) renames whatever is at
`~/.local/bin/farhelm`, unless it is Farhelm's own link, to `farhelm.replaced-<time>` and returns a note. A run from
Terminal prints that note. In a background update the installer's output goes to the app's log (`spawn_installer`,
`crates/farhelm-desktop/src/updater.rs:1537-1589`), which an app opened from the Dock has nowhere to show. A link that
the user deleted on purpose also comes back.

To verify, follow the note from `place_link` to the updater.

Fix: let updates that the app starts leave an occupied or missing command alone, because the app does not need the link.
Otherwise show the note in the window after the update.

Confidence: confirmed from source; nothing was run.

Suggested bucket: `other`. The file is kept under a visible name, so nothing is lost, but the change is unannounced and
returns with every update.

Possible cover: R-YJSNC says that such a file is kept under a visible name and reported, and that the install proceeds.
In a background update the report does not reach the user, so the rule is not met.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
