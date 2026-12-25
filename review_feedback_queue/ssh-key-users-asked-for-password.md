# Managed checkouts always use HTTPS, and nothing tells SSH key users

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You use GitHub with an SSH key, and `git clone git@github.com:...` works on your machine or server. In Farhelm you
choose a managed checkout of a private repository and launch. The terminal asks "Username for https://github.com", and
your account password is refused, because GitHub takes only tokens there. For an agent without a terminal the clone
simply fails. The docs told you that Farhelm uses "your normal Git credentials on that host", which is what you believe
you have.

A public repository clones, but the agent's push later meets the same prompt. Nothing says that Farhelm always uses
HTTPS, or that choosing a GitHub token for the server would solve it.

## Details

`clone_url` builds only `https://github.com/<owner>/<name>.git` (`crates/farhelm-proto/src/github_checkout.rs:143-145`),
the launch refuses any other address (`crates/farhelm-supervisor/src/launch.rs:3417`), and the checkout's origin stays
that address (R-T14D8). The repository field accepts only owner/repo and says "GitHub repository to clone (owner/repo)"
(`crates/gui/farhelm-gui/src/launcher/view/checkout.rs:929`); neither the launcher nor Settings, Checkouts mentions
HTTPS or SSH keys. A failed clone ends with a stage name and an exit status
(`crates/farhelm-supervisor/src/launch.rs:3367-3412`).

Three ways out exist and none is named where the user is stuck: a GitHub token in the host's Credentials settings
(`crates/gui/farhelm-gui/src/hosts/settings/credentials.rs:97`), a Git credential helper such as the one `gh` provides,
or a Git `insteadOf` rule that rewrites GitHub addresses to SSH, which preparation deliberately keeps working. The first
is not offered for the user's own computer (R-QXX9C), so there only the other two remain. The website mentions neither
of those, and its sentence in `using/start-a-session.mdx:150` credits a configured token to sandboxes and containers
only.

Fix: say in the launcher's checkout help and in the docs that checkouts use HTTPS and how to sign in. Print one line
before the first Git command, and when the clone stage fails name the same remedies. Offering SSH as a per-host choice
would be the larger answer.

Confidence: confirmed from source and docs for the HTTPS-only address and the silence; Git's prompt and GitHub's refusal
of account passwords are general knowledge and were not observed. Suggested bucket: `high`: SSH keys are a common way to
use GitHub, and this blocks the first private checkout without naming the cause. Possible cover: R-TJCEE specifies the
HTTPS address with the user's ordinary Git credentials and gives no reason or acceptance; R-AJ5AV mentions the rewrite
to SSH only as a gap for tokens. The double sign-in prompt and a recipe without a token are separate findings.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
