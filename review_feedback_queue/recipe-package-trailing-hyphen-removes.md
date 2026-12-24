# A recipe package typed with a trailing hyphen is removed instead of installed

Reviewed commit: 4e37eb7dfda23b360aa77897bab84c00336c7631

## TLDR

If a recipe's package list contains a word with a stray trailing hyphen (for example a half-typed python3-), the recipe
editor accepts it as a valid package name. The build then asks the package manager to remove that package, and whatever
depends on it, rather than install it. The build can succeed and save an image that silently lacks software.

## Details

Bucket: `other`. Needs a typo, and the damage is confined to an image that can be rebuilt.

From the whole-codebase review at `4e37eb7dfda23b360aa77897bab84c00336c7631` (run
`f1a108c4-0585-4d24-b2d5-a858ee355b4a`, Claude Code `claude -p`, `claude-opus-5-6` at high effort under
`persistent-review`). Reviewer record `proto-direct-grid-3/l4`. Source and contract analysis only, unless the text says
otherwise.

Coverage check when recorded: R-EB2EB covers the leading character only. (crates/farhelm-proto/CONTRACT.md R-EB2EB)

Location: `crates/farhelm-proto/src/recipes.rs:743`.

`package_word_is_valid` (`crates/farhelm-proto/src/recipes.rs:730-759`) allows '-' anywhere after the first byte of the
name, anywhere in the architecture and anywhere in the version, so NAME-, NAME:ARCH- and NAME=VERSION- are all valid.
`check_recipe` (903-920) is the only grammar check, run by the editor
(`crates/gui/farhelm-gui/src/settings/recipes/draft.rs:214`) and by the helm
(`crates/farhelm-helm/src/environment/recipes.rs:194`). The word is shell-quoted and passed to 'apt-get -q -y ...
install' (`crates/farhelm-helm/src/tensorlake/build_script.rs:148-176`), which Tensorlake and Podman builds share.
apt-get(8), install: 'If a hyphen is appended to the package name (with no intervening space), the identified package
will be removed if it is installed.' Quoting does not change this, for the reason the module gives for refusing a
leading '-' (`recipes.rs:726-728`), and -y answers the prompt. The error text at `recipes.rs:918` and the test
`package_words_are_debian_names_only` (`crates/farhelm-proto/src/tensorlake/recipes_tests.rs:262-306`) both claim only
Debian package names pass; the test has no trailing-hyphen case.

Fix: refuse any word ending in '-' and add cases for all three forms.

Confidence: confirmed for NAME- by source and the apt-get manual, not executed. That apt strips the hyphen the same way
after an architecture or a version is likely; the manual does not say so.

Possible cover: R-EB2EB (package words must start with a lowercase letter or digit) covers the leading character only.
