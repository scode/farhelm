# Linux completion can name the just-deleted program as a retained data folder

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

A file where Farhelm expects a data folder is reported as retained data even if uninstall just deleted it.

## Details

### Source from `uninstall/f5`

Change under review: 1b67c8b07d515b551bc67b597e7dca378c4b3eb7

Location: `crates/farhelm/src/uninstall.rs:536-540`

The preview and completion use the same list (crates/farhelm/src/uninstall.rs:158-166,229-244). existing_data_dirs
accepts any existing entry, including a regular file. On Linux with XDG_STATE_HOME set to the flat installation
directory the candidate is the program itself. No runtime locks require it to be a directory (440-475). Even a separate
regular file at the default path is misreported. Check directory metadata and distinguish unreadable locations. The test
at 895-951 creates only directories or missing paths.

Suggested bucket: other, misleading report in unusual layouts. Confidence: confirmed by source.

Possible cover: R-S2GM6

Proposed drop: none
