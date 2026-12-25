# The alert about a failing login shell shows its first output, not the last error

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

If the user's shell fails, Farhelm refuses to open and quotes what the shell printed. It keeps the beginning and drops
the end. Shells with many plugins print warnings first, and the line that explains the failure comes last. The user
reads unrelated warnings, run together with codes in place of line breaks, and repairs the wrong thing.

## Details

`wait_for_shell` collects the shell's error output only until 1024 bytes are full and throws away the rest
(`crates/farhelm-desktop/src/login_path.rs:28`, `:213`, `:233-234`). The message then cuts again at 1024 bytes after
escaping (`:75-86`), where one line break takes eight. It does not say that the excerpt is the beginning.

To verify, read those lines. The test `login_failure_reports_only_bounded_stderr_before_descendants_exit` asserts that
later text is missing.

Fix: keep the last 1024 bytes, mark the cut at the front, drop color sequences and show a line break as a visible
separator. The plan `app-starts-and-explains`, PR 3, moves the shortening into a helper used for another message too, so
it is best done together with or after that.

Confidence: confirmed from source.

Suggested bucket: `other`. It only affects the explanation of a rare refusal, though that refusal blocks the whole app.

Possible cover: R-H3HCV asks for a bounded, escaped excerpt in one line. It does not say which end.

Found by the whole-product user-experience review at `a81241ccde7526f6b3020e5624c9e9c6accffef9`, by reading source.
Nothing was run. The later main it was checked against still behaves the same.
