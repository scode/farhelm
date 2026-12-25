# A mistyped repository looks ready, and only a Git login question after launch hints at a problem

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user types "acme/servcie". The launcher offers it as the first choice, shows the exact folder it will use and allows
Launch. Nothing says that Farhelm never checked whether the repository exists. After the launch, the session's terminal
most likely asks for a GitHub username. The user thinks that their login is broken and tries a password, when the cause
is a typing mistake. The session then has to be deleted and set up again, together with its prompt.

## Details

`github_checkout_preview` (crates/farhelm-supervisor/src/service/core.rs:6127) reads the owner and name, looks for a
free folder name and returns. It never contacts GitHub. `repository_choices`
(crates/gui/farhelm-gui/src/launcher/view/checkout.rs:254-273) puts any well-formed typed pair at the top of the list,
where it looks like a repository used before. `git_preparation_command` (crates/farhelm-supervisor/src/launch.rs:3119)
keeps Git's prompts on in terminal sessions, so that a user with a private repository can log in.

A small fix marks a typed repository that is not in the history as "not checked". Another prints one line in the
terminal before the clone that names the repository and says that a login question can also mean that it does not exist.
A larger one asks the host during the preview whether it can reach the repository, and warns without blocking, because
the host may be offline or need a login.

`CONTRACT/checkouts.md` explains that the clone runs in the terminal so that prompts and failures are visible. R-4X34Q
says that suggestions do not search GitHub. Neither speaks of a repository that was not checked.
`failed-clone-repository-stays-suggested.md` covers what is remembered afterwards.

Confidence: the missing check is confirmed from source. That GitHub answers with a login question for a repository that
does not exist is likely and was not checked; if it reports "not found" instead, the problem is smaller. Suggested
bucket: other, because a typing mistake costs one failed launch.

This entry came from the whole-product user-experience review.
