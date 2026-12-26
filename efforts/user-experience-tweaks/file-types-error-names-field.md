# A mistyped file type list is refused with an internal name

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

In Settings, Terminal, type `md, tar.gz` in the file types field and press Save. The red line reads: open_extensions
entry "tar.gz" must use letters, digits, +, - or _ and no inner dot. Nothing in the app is called open_extensions.
Typing `md txt pdf` with spaces gets the same sentence, which never says that commas are what is missing.

## Details

`OpenExtensions::parse` builds all its refusals with that name (`crates/farhelm-proto/src/open_extensions.rs:39-76`):
the entry's characters, its length, the number of types and the total length in bytes. The field stores the reason and
draws it unchanged (`crates/gui/farhelm-gui/src/settings/file_types.rs:217-223` and `322-334`).

A fix words the reasons for the person typing, for example: "tar.gz" can't contain a dot. Use the last part only, such
as gz. Separate types with commas. The helm uses the same parser (`crates/farhelm-helm/src/preferences.rs:163-164`), and
its test at line 952 requires the field name in the reply, so the route can add the name for API callers.

Confidence: confirmed from source.

Suggested bucket: `other`. The message is next to the field and the text is kept.

Possible cover: `R-66G6T` says that a refused save shows the reason inline, and not in which words.

This came from the whole-product user-experience review. It was read in source, not run.

`file_types_tests.rs:204-205` in the app pins one of the sentences.
