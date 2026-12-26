# Sessions started without a name in one folder all get the same name

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts three Claude sessions in the same project folder and leaves the optional Name field empty; its placeholder
says "Farhelm names it". All three rows read "app", with the same agent, host and folder. They can be told apart only by
status and age, which keep changing, or by opening each. Deleting one asks about "app", which does not say which.
Farhelm's own checkouts avoid this by numbering their names.

## Details

This came from the whole-product user-experience review. It rests on reading the source; nothing was run.

When no title is given, the supervisor uses the last part of the folder's path and does not look at other sessions
(`crates/farhelm-supervisor/src/service/core.rs:10162-10180`). The launcher's placeholder is at
`crates/gui/farhelm-gui/src/launcher/view.rs:2781`. A row shows status, title, agent, age, host and folder, and the
hover card adds only times, so two such sessions differ in nothing lasting. A quick launch opens the rename dialog
afterwards, which helps there. A launch from the launcher does not.

To verify, create two sessions in one folder without a title and compare their titles.

Fix: add a number to a generated name when another listed session on that host already has it, as managed checkouts do.
Alternatively, show the name and the clash in the launcher before the session starts. A title the user typed should stay
as typed.

Confidence: confirmed from source.

Suggested bucket: `other`. It is common, but renaming solves it.

Possible cover: R-1E95E says that cloning does not make titles unique and that a duplicate title is allowed, "the same
as any other create". That permits duplicates without giving a reason, and it does not speak of names Farhelm chooses.
R-MB1V6 says only that an omitted title is generated.
