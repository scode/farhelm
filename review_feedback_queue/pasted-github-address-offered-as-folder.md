# A GitHub address pasted into the launcher is offered as a folder instead of a repository

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The launcher hints "gh:owner/repo clone a repo". A user copies a repository's address from the browser or GitHub's clone
button and pastes it into the command box. The highlighted offer is "Use this path: https://github.com/acme/widgets", so
Enter replaces their folder with the web address, and launching fails with words about absolute paths. Typing "gh:"
before the address gives "No repository matches. Type owner/repo directly."; they have to trim the address by hand.

## Details

`scoped` (crates/gui/farhelm-gui/src/launcher/search.rs:82-108) does not treat `https` or `git@github.com` as a label,
so the whole address is unlabelled text. `path_shaped` (crates/gui/farhelm-gui/src/launcher/search.rs:515-517) is true
for anything with a slash, which offers the two path rows (crates/gui/farhelm-gui/src/launcher/search.rs:808-811). Under
`gh:`, `repository_choices` (crates/gui/farhelm-gui/src/launcher/view/checkout.rs:254) relies on `parse_github_repo`
(crates/farhelm-proto/src/github_checkout.rs:214), which accepts exactly `owner/name`. The refusal the user finally sees
comes from crates/farhelm-supervisor/src/service/core.rs:4396 and does not mention repositories.

To verify, call `search` with both address forms, with and without `gh:`.

A fix would recognize GitHub web and clone addresses in the search and in the Repository field, and offer the repository
row built from the owner and name.

Confidence: confirmed from source. Bucket: `other`; the user can retype owner/repo, though the chosen folder is
replaced. R-V4HG8 specifies what an owner and a repository name may contain, and R-PZ31S the owner/repo form in the
message. Neither speaks of addresses. `slash-text-becomes-unusable-folder.md` shares the path test; a fix there alone
would leave the user without the repository offer. This finding came from the whole-product user-experience review and
was read from source, not run.

In the Repository field, "No repository matches. Type owner/repo directly." suggests that Farhelm looked the repository
up. It did not, because suggestions come only from earlier launches (`repository_empty_message`,
`crates/gui/farhelm-gui/src/launcher/search.rs:986-998`). The user may conclude that the repository is not accessible.
At the least the message should say to use owner/repo and not the full address.

The forms to read are https://github.com/owner/repo and git@github.com:owner/repo, with or without ".git" or a trailing
slash. Show the plain pair as a suggestion that the user still has to choose. The grammar of the command line and of
stored settings can stay strict. `docs/github-checkouts.md` repeats the rule that there is "no URL, branch or shell
fragment", so the rule and that page should mention the conversion. `git-suffix-repository-clones-wrong-address.md`
covers a trimmed address that keeps ".git".
