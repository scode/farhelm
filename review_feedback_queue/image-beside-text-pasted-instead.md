# Pasting spreadsheet cells into a terminal uploads a picture of them, and no command pastes the text

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user copies some cells in a spreadsheet and presses Cmd+V in a session. Instead of the numbers, Farhelm uploads a
picture of them and types the picture's file path at the cursor. In a shell the path is useless, and an agent has to
read the values off an image. Nothing says that the text was left out. Paste via File Upload does the same. The only way
to get the text in is to paste it into another app, copy it again as plain text and come back.

## Details

Both paste commands read the clipboard through `crates/gui/farhelm-gui/src/terminal/attached.rs:1650` (`start_paste`),
which asks for the payload. On macOS `read_payload` returns the first offered image type before it looks at text
(`vendor/gpui_platform_macos/src/pasteboard.rs:122-153`), so the text never reaches Farhelm. `classify`
(`crates/gui/farhelm-gui/src/terminal/attachments.rs:180-207`) also puts images before text, and the test
`precedence_is_files_then_images_then_text` pins it. If the offered image cannot be read, the paste does nothing and
says nothing, although text was there.

The order exists for copied web images, whose text is only a label or an address (the doc comment on `read_payload` says
so). A fix must keep that case working.

Fix: when real text accompanies an image and there is no file, type the text unless it is only the image's label or
address; or add a Paste as Text command, which leaves the present order alone. The product documentation says that plain
Cmd+V pastes text straight into the terminal.

Confidence: confirmed from source for the precedence. Unverified premise: which applications put both on the clipboard.
Spreadsheets on macOS are known for it, but none was checked.

Suggested bucket: `other`. The result is visible and nothing is lost, but there is no way out inside the app.

Possible cover: R-ZT4FW (`CONTRACT/attachments.md`) specifies files, then image data, then text, without a reason and
without mentioning text whose picture came along. R-3FK26 accepts silent clipboard failures, which this is not.

From the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`. The conclusions come from
reading source and specs; nothing was run. The code named here is unchanged on the main the finding was recorded
against.

Offering both forms in the Edit menu is another way out. The vendored code may change only together with its patch file
(`vendor/README.md`). Linux was not traced.
