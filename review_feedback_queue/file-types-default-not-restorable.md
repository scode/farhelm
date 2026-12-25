# The default list of file types cannot be restored after a change

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user replaces the list in "File types to open with Cmd-click", and later wants the original back. The field shows only
their own list, Discard returns to that same list, and there is no reset. The natural attempt, emptying the field and
saving, turns opening off for every type. They have to find the ten names on the website and type them again. The
waiting alert's wording in Notifications has a "Reset to default".

## Details

The default is a constant (`crates/farhelm-proto/src/open_extensions.rs:12`) that the field shows only while nothing was
ever saved (`crates/gui/farhelm-gui/src/settings/file_types.rs:81-83`). Save always sends the text, so an empty field
stores an empty list (`crates/gui/farhelm-gui/src/settings/file_types.rs:217-231`). The help says what a blank field
does and not what the default is (`crates/gui/farhelm-gui/src/settings/file_types.rs:60-61`). The helm already accepts a
null value as "never chosen" (`crates/farhelm-helm/src/preferences.rs:970-976`).

A fix adds "Reset to default" while the stored list differs from the default, or names the default list in the help.

Confidence: confirmed from source.

Suggested bucket: `other`. Retyping ten short names is a workaround.

Possible cover: `R-BTDV3` states the default and that an empty list disables opening. It does not discuss going back.

This came from the whole-product user-experience review. It was read in source, not run.
