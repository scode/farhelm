# Repositories of company-managed GitHub accounts cannot be used for a managed checkout

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A developer whose company manages its GitHub accounts has a user name such as jdoe_acme. They type "jdoe_acme/tools" in
Repository, and the list says "No repository matches. Type owner/repo directly." That is what they just did. Farhelm
does not accept an underscore in the owner's name, and it does not say so. There is no other way to make a managed
checkout of a repository under that account.

## Details

`validate_owner` (crates/farhelm-proto/src/github_checkout.rs:238) allows only ASCII letters, digits and single hyphens
inside the name. `repository_choices` (crates/gui/farhelm-gui/src/launcher/view/checkout.rs:254-273) drops the parser's
reason, and `repository_empty_message` (crates/gui/farhelm-gui/src/launcher/search.rs:986-998) shows its general
sentence. The command line does name the allowed characters. The refusal would also hit any older account whose name
ends in a hyphen or has two in a row.

A fix accepts the underscore in the owner's name. It is as safe in the clone address and in a folder path as in a
repository name. The launcher should also show the parser's reason when the text has exactly one slash and is still
refused, which helps with other mistakes too. `pasted-github-address-offered-as-folder.md` is about the same sentence
for a different input.

R-V4HG8 in `CONTRACT/checkouts.md` specifies the grammar and does not mention these accounts, so it would change with
the fix.

Confidence: the refusal and the words are confirmed from source. That managed accounts carry an underscore and a company
suffix is likely, from GitHub's documented naming, and was not checked in this review. If it is wrong, only the
unhelpful message remains. Suggested bucket: other. It blocks managed checkouts completely, but only for repositories
under such personal accounts; an ordinary clone in a folder session still works.

This entry came from the whole-product user-experience review.
