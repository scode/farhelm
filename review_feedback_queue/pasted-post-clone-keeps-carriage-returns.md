# A post-clone script pasted with Windows line endings fails because of invisible characters

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user copies a setup script from a file with Windows line endings into Settings, Checkouts, Post-clone command. It
looks right and saves. In every new checkout the shell then sees an extra invisible character at the end of each line,
so a folder is not found or a block does not parse. Comparing the setting with the original shows no difference.

## Details

The module comment at `crates/gui/farhelm-gui/src/components/text_input.rs:62-63` says that a pasted CR LF "keeps the
`\r` at the end of the first line". `validate_post_clone` (`crates/farhelm-helm/src/checkout_config.rs:1717`) refuses
only a NUL byte and too much text, and `post_clone_command` (`crates/farhelm-supervisor/src/launch.rs:3138-3145`) hands
the text to the shell.

Turning CR LF into LF on paste in the growing box would fix every multi-line field at once; doing it when the command is
saved would fix this one.

Confidence: likely. Farhelm's part is confirmed from source. The unverified premise is that common editors on macOS and
Linux put a file's Windows line endings on the clipboard.

Suggested bucket: `other`. It needs a source file with Windows line endings, but the failure is hard to diagnose.

Possible cover: none found. If the premise turns out false, the filter "Harm whose route is not established in shipped
code" applies.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
