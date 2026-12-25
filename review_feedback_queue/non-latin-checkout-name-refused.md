# A checkout session cannot be named in Russian, Japanese, Arabic or another non-Latin script

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user who names sessions in their own language picks a repository and types "Исправить вход" or "修复登录" in Name.
Where the folder should appear, they read "the name contains no usable characters; use letters, digits or hyphens", and
Launch is held back. They did use letters. Leaving Name empty and renaming the session afterwards to the very same text
works, but nothing says so. Names that mix scripts fail in another way: "исправить API" and "удалить API" both get the
folder bar-api, so the second is refused as already taken.

## Details

`slugify` (crates/farhelm-proto/src/github_checkout.rs:418) keeps only ASCII letters and digits for the folder name, and
`checkout_basename` (line 360) refuses a name with nothing left. The host words that refusal at
crates/farhelm-supervisor/src/service/core.rs:6191-6203, and the launcher shows it in the Folder line.

The session's title is stored separately from the folder name, and R-784JA covers a session that is renamed after
launch. So the folder name's limits do not require the title to be ASCII. A fix uses the numbered folder name, such as
bar-1, when the typed name has letters or digits but none of them ASCII, and keeps the typed title. A name made only of
punctuation can still be refused. If the refusal stays, it should say "The folder name needs at least one letter from a
to z or a digit. Leave Name empty to get a numbered folder."

Two rules in `CONTRACT/checkouts.md` need a decision: R-E5V41 (the folder uses the title's lowercase ASCII slug) and
R-K7H20 (empty slugs are refused). Neither gives a reason for refusing such names. Naming the clashing folder in the
"already exists" message, which would explain the second case, belongs to `checkout-refusals-omit-path-and-setting.md`.

Confidence: confirmed from source; not run. Suggested bucket: other. It hits these users on every named checkout, but an
empty name works.

This entry came from the whole-product user-experience review.
