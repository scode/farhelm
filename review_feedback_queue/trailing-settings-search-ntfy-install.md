# Settings search misses ‘install’ in the new ntfy Topic help, ‘subscribe’ already works

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

Searching for “install ntfy” misses the new help about installing the phone app.

## Details

Review report credentials-1/l2 on c1b50344074013acdd3c6d7af31b3cccc0e3e570

Correction to previous example. crates/gui/farhelm-gui/src/settings/ntfy.rs:508-511 includes “Subscribe” in
field.words(), so that term works. The static Topic help at :1473-1478 adds “Install the ntfy app” separately.
settings/search.rs:610-624 indexes only the field words and TOPIC_HELP (:103-104 in ntfy.rs). Neither contains
“install”, nor do the synonyms at search.rs:82. Trace Entry::matches at :137-156. Share the static help as a constant
and add it to Topic's extra help, checking that “install ntfy” finds Topic.

Suggested bucket: other, a search omission. Confidence: confirmed by source.

Possible cover: R-JTDBW requires lookup by help text.

Proposed drop: none
