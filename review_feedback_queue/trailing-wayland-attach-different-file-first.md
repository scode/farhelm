# Wayland can attach a different file when the first Linux path component is a letter followed by a pipe

Reviewed commit: 49decf6cd3ac5fbce2096628ce492c34c42abcfd

## TLDR

Copying a file from a root-level folder named with a letter followed by a vertical bar can attach the corresponding file
under a colon spelling instead, or fail to find the file.

## Details

Review misc-1/l1 at 49decf6cd3ac5fbce2096628ce492c34c42abcfd

Confirmed the spelling change in the pinned url 2.5.8 parser.rs:1343–1362. It replaces the pipe with a colon even for
local file URIs, only reporting FileWithHostAndWindowsDrive if a host is present.
vendor/gpui_platform_linux/src/linux/wayland/clipboard.rs:584–613 mentions this exception but allows NonUrlCodePoint and
converts the already altered URL. Collecting components cannot recover the original character.
crates/gui/farhelm-gui/src/terminal/attachments.rs:215 takes these paths as the offered files (CONTRACT/attachments.md
R-PGWZB). Check round-trip identity of the first path component, including a root-level file itself. Encode a literal
pipe in that path segment before URL parsing while retaining authority checks.

Suggested bucket: highest, as the wrong file can be transferred to a remote session when both files exist. The naming
pattern is rare. Confidence: confirmed by static source analysis for a local file URI with this raw character. No
runtime observation.

Possible coverage: none. The source comment describes the conversion without accepting the effect.

Synthesis confirms a producer. Commit 49decf6cd3ac5fbce2096628ce492c34c42abcfd reports COSMIC's source uses unescaped
pipes. clipboard.rs:586–588 identifies Url::from_file_path. Independently, url 2.5.8 lib.rs:2553–2569,2948–2983
constructs the serialized Unix URI directly without parsing it. parser.rs:19–42 leaves the pipe out of
SPECIAL_PATH_SEGMENT, including in the first component. Thus the producer can emit the raw spelling that reparsing
changes. This is a source-based conclusion, with the COSMIC call site attributed to the commit, not an observed desktop
paste.
