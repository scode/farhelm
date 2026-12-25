# Dropping a folder with files says that nothing was uploaded, although the files were

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user selects three files and a folder and drops them on a session. The paths of the three files are typed. A red
message also says: "assets is a folder", "only files can be attached, so nothing was uploaded". The second half is
untrue, and the user may delete the paths or drop the files again, which makes second copies on the host.

## Details

`Attachments::attach` (`crates/gui/farhelm-gui/src/terminal/attachments.rs:842`) queues every item of a drop separately.
When its turn comes, a folder ends as `Outcome::Directory`, and `finished` (`:1016`) adds a line made of its name and
`DIRECTORY_TEXT` (`:257`), which speaks for the whole drop. The other items upload as usual. Chats use the same code.

Fix: word it for the folder alone, for example "assets is a folder, so it was skipped. Only files can be attached."
`plans/queue/files-arrive-whole.md`, PR 1, edits the messages around this one and could take it along; as written it
keeps the text. To verify, offer a file and a folder together and read the strip.

Confidence: confirmed from source. Suggested bucket: `other`; one misleading sentence with a small consequence.

Possible cover: R-9A5T9 (`CONTRACT/attachments.md`) requires a visible error for a folder and does not fix the words.

This came from the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. Nothing was run.

The test `a_queued_directory_holds_its_slot_until_it_fails` in `crates/gui/farhelm-gui/src/direct_agent/tests.rs` drops
a file and a folder, sees the file attached, and expects these words.
