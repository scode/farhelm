# Pasting files copied in COSMIC's file manager silently skips names containing [ ] ^ or |

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

On Linux with the COSMIC file manager, pasting copied files into a session leaves out any file whose name contains [ ] ^
or |, such as `photo[1].png`, with no message. The other files attach and nothing says that one is missing. If it was
the only file, its path on the user's own machine is pasted as text instead. Dragging the same file in works.

## Details

Bucket: `other`. The omission is silent, but it needs one particular file manager and an uncommon character in the name,
and no stored data is lost.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `gpui-patches/f1`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-3FK26 makes clipboard failures silent because 'the operating system's clipboard behavior
is outside this system's control'. Here the read succeeds and Farhelm's own parsing drops the file.

Location: `vendor/patches/gpui/attachment-clipboard/gpui_platform_linux-0.3.0.patch:609`

`local_file_uri` (patch line 609; tree `vendor/gpui_platform_linux/src/linux/wayland/clipboard.rs:577`) parses with a
`syntax_violation_callback` (`clipboard.rs:589`) and rejects the line on ANY violation except ExpectedFileDoubleSlash.
url 2.5.8 (locked in Cargo.lock) reports `SyntaxViolation::NonUrlCodePoint` for every character outside the URL code
points, among them [ ] ^ | (`src/parser.rs:1704-1741`). That notice does not stop the parse, so only the callback causes
the rejection. The same crate's own `Url::from_file_path` leaves those four unescaped: it encodes with
`SPECIAL_PATH_SEGMENT` (`src/lib.rs:2952-2976`; `parser.rs:20-42`), which does not contain them. So Farhelm refuses
addresses that the crate it parses with writes.

Producer: pop-os/cosmic-files, master as fetched for this review, `src/clipboard.rs`, `ClipboardCopy::new` builds
text/uri-list from `Url::from_file_path` and offers the plain path as text/plain beside it; its `Cargo.toml` asks for
url 2.5. Not affected: Qt and KDE programs that build URLs with `QUrl::fromLocalFile`, which escapes brackets in
setPath's DecodedMode (qtbase 6.8 qurl.cpp:837-842, 2387-2397, 3394). GLib-based file managers escape them too, from
memory, unchecked.

What happens next: `parse_file_uri_list` (`clipboard.rs:563`) drops rejected lines with `filter_map` and no log.
`decode_payload` returns a non-empty partial list as success; an all-rejected list returns Ok(None), and `read_payload`
then moves on to the image or text flavor, here the plain path. The drag path,
`vendor/gpui_platform_linux/src/linux/wayland/client.rs:3022-3023`, parses the same MIME type with plain `Url::parse`
and `to_file_path`, so it accepts these files. Callers: `crates/gui/farhelm-gui/src/terminal/attached.rs:1647` and
`crates/gui/farhelm-gui/src/direct_agent/view.rs:5592`,5673. R-ZT4FW (`CONTRACT/attachments.md`) classifies paste and
drop alike, file references first.

Test gap: `attachment_clipboard_prefers_local_files_from_a_mixed_list` covers an escaped space and a bad escape only.

To verify: add 'file:///files/a[1].png' to that test's list.

Fix: ignore NonUrlCodePoint, or reject only FileWithHostAndWindowsDrive (the repair the function's comment is about) and
PercentDecode.

Confidence: confirmed from source, not observed.

Possible cover: R-3FK26 makes clipboard failures silent, but its stated reason is that 'the operating system's clipboard
behavior is outside this system's control'; here the read succeeds and Farhelm's own parsing drops the file, so it does
not read as acceptance.
