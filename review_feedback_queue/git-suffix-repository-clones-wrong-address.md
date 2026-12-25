# A repository typed with ".git" is accepted, then cloned from an address ending in ".git.git"

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user trims a copied clone address to "acme/bar.git". The launcher offers it as a repository, shows a folder for it and
lets the user launch. The session starts, and Git then asks for a repository named bar.git, which almost certainly does
not exist. In the session's terminal this shows up as a failed clone, or as a question for a GitHub username. Nothing
points at the ".git" ending, and a failed session is left to delete.

## Details

`parse_github_repo` (crates/farhelm-proto/src/github_checkout.rs:214) accepts dots in the repository name and removes
nothing. `clone_url` (line 143) adds ".git" to whatever was typed. The test `git_suffix_is_not_stripped` (line 697)
expects the address https://github.com/acme/bar.git.git. The function's documentation says that such a name "will simply
fail to clone later", and that removing the ending would silently turn a typo into a different repository.

That concern does not apply if the launcher shows the name without the ending as the suggestion to pick, or refuses it
with "Leave off .git". The first fits together with accepting a pasted address, described in
`pasted-github-address-offered-as-folder.md`. Git's own prompts are on in terminal sessions (`git_preparation_command`,
crates/farhelm-supervisor/src/launch.rs:3119), which is why a username question can appear.

R-V4HG8 fixes the grammar and does not mention the ending.

Confidence: the acceptance and the doubled ending are confirmed from source. It is likely, but was not checked, that
GitHub serves nothing at the doubled address and allows no repository whose name ends in ".git". If such names were
possible, removing the ending would make them unreachable. Suggested bucket: other, because it is an occasional slip
that costs one failed launch.

This entry came from the whole-product user-experience review.
