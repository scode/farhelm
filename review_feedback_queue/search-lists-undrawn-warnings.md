# Settings search offers file type warnings that are not on the page

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Search Settings for "browser" and one result reads "An agent-written page may run in your browser". It sounds like a
risk that applies now and can be changed. Choosing it opens the Terminal page at its top, and the sentence is nowhere on
it. It appears only after a type such as html is added to the list of file types to open, and nothing says so.

## Details

The catalog always lists both warnings as results with `Target::Top`
(`crates/gui/farhelm-gui/src/settings/search.rs:406-417`). The page draws a warning only for a risky type in the current
list (`crates/gui/farhelm-gui/src/settings/file_types.rs:88-103` and `318-321`), and every default type is safe
(`crates/farhelm-proto/src/open_extensions.rs:7-12`). The search tests stage both kinds of warning so that these entries
have something drawn (`crates/gui/farhelm-gui/src/settings/search/tests.rs:778`), so the ordinary state is not exercised
there.

A fix makes the warnings' words part of the file types entry, which focuses the field, or lists them only while they are
drawn.

Confidence: confirmed from source.

Suggested bucket: `other`. It is a dead end in search and changes no setting.

Possible cover: `R-2KR14` sends "a help entry" to the top of its section, and does not discuss help that is not on the
page.

This came from the whole-product user-experience review. It was read in source, not run.
