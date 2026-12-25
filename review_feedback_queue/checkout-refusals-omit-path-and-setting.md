# Checkout refusals say "title" and "checkout root" and leave out the folder and the setting to change

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user reuses a session name for a repository and reads "a directory with that checkout name already exists; choose
another title". The form has no title, only Name, and the message does not say which folder is taken. The Folder line,
where the path would be, shows the message instead. Someone whose configured checkout folder is really a file reads "the
checkout root is not a directory". If the folder cannot be listed, the whole message is "Permission denied (os error
13)". If it lies inside another checkout, the advice is "Choose a path outside it", but the form has no path to choose.
In each case the user has to guess which folder is meant and that the setting is called Checkout folder.

## Details

The words come from the supervisor. `github_checkout_preview` (crates/farhelm-supervisor/src/service/core.rs:6127) has
"choose another title" at lines 6191-6203, and passes on an error from listing the folder without any context at lines
6171-6184. `checkout_path_too_long` (line 2850) says "choose a shorter checkout root or title".
`fresh_root_constraint_error` (line 2881) says to choose a path outside the other checkout. `resolve_checkout_root`
(line 10321) says "the checkout root is not a directory" at line 10383.

The launcher shows a failed preview's words in the Folder line instead of a path
(crates/gui/farhelm-gui/src/launcher/view/checkout.rs:1072-1110). Its field is labelled "Name (optional)"
(crates/gui/farhelm-gui/src/launcher/view.rs:2795-2817), and Settings calls the folder "Checkout folder" and "Default
checkout folder". One message already names both settings correctly, for a folder that cannot be used at all
(crates/farhelm-supervisor/src/service/core.rs:10336-10346), but even that one leaves out the path.

A fix is one wording pass: name the full path, say "name" and "checkout folder", and end every refusal caused by the
folder with the advice from the good message. An example is "/srv/work/bar-fix-parser already exists. Choose another
name." The launcher recognizes a taken name by its text (`OCCUPIED`,
crates/gui/farhelm-gui/src/launcher/view/checkout.rs:91), so that constant has to change together with the message. The
command line's option is called `--title`, so its output may need its own words.

Naming the folder also explains a clash between two different names. "Fix логин" and "Fix поиск" both become repo-fix,
because only unaccented Latin letters and digits count. Related entries with their own causes are
`missing-checkout-folder-name-called-taken.md`, `non-latin-checkout-name-refused.md` and
`unwritable-checkout-folder-previewed-as-ready.md`.

R-0GZCQ asks for a concrete, actionable error. No rule fixes the present words, but several tests repeat them.

Confidence: confirmed from source; not run. Suggested bucket: other, because the user can find the cause by opening
Settings.

This entry came from the whole-product user-experience review.
