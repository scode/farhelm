# Errors in the checkout settings call things by names the page does not use

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user saves a wrong path as the "Default checkout folder" and reads that the "checkout root" must be an absolute path.
If the switch "Keep a checkout ready for faster launches" cannot be saved, the line under it speaks of "the cached
checkout setting". Neither name is on the page, so the user has to work out what is meant.

## Details

`validate_root_path` and `validate_root` (`crates/farhelm-helm/src/checkout_config.rs:1681-1712`) use the command line's
vocabulary, one of them even advising "use clear-root to unset it", and `put_setting` (`:1173-1192`) returns the text to
the app, which shows it as sent. The switch's prefix is at `crates/gui/farhelm-gui/src/settings/checkouts.rs:98-103`.

A fix says "checkout folder" in the shared text and names the switch by its label.

Confidence: confirmed from source.

Suggested bucket: `other`. The user can usually work out what is meant.

Possible cover: none found.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
