# A private repository in a new sandbox fails without naming the recipe's missing token

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A private repository clones without trouble on your own machine, so you launch it in a new sandbox. A new sandbox has no
GitHub sign-in unless its recipe names a token, and this recipe does not. The session stops at "Username for
https://github.com", your account password is refused, and the session ends in an error about a repository cache. The
sandbox keeps billing until you delete it. Nothing before the launch or after the failure mentions the recipe's GitHub
token.

## Details

`crates/farhelm-helm/src/sessions.rs:1230-1236` checks only that the repository name parses. No code in the launcher or
the create path looks at the recipe's token choice. The launcher's folder line says "Cloned inside the new environment
once it starts" (`crates/gui/farhelm-gui/src/launcher/view/checkout.rs:1087`).

In a terminal launch Git may prompt (`crates/farhelm-supervisor/src/launch.rs:3119-3127`); an agent without a terminal
gets no prompt and its clone fails. The error is a stage name and an exit status
(`crates/farhelm-supervisor/src/launch.rs:3232-3302`), and Restart refuses to repeat the preparation
(`crates/farhelm-supervisor/src/launch.rs:2965`). Only the recipe editor's help
(`crates/gui/farhelm-gui/src/settings/recipes/editor/credentials.rs:430`) and the sandbox guide on the website mention
the token.

Fix: beside the folder line, when the chosen recipe has no token, say "This recipe has no GitHub token, so a private
repository will not clone." When the clone fails in a sandbox or container, say the same and name Settings → Recipes.
Farhelm cannot know beforehand that a repository is private, so the text has to be conditional.

Confidence: confirmed from source that nothing warns; the prompt and GitHub's refusal of an account password are known
Git and GitHub behavior and were not observed. Suggested bucket: `other`: a token pasted at the prompt works. Possible
cover: R-20EX4 keeps the prompt visible and does not accept the missing advice. The error's wording and the HTTPS-only
clone on ordinary hosts are separate findings.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
