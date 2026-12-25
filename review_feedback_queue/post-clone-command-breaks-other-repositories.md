# One post-clone command runs in every repository, so an install command stops launches where it does not fit

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The docs suggest a post-clone command for installing dependencies, so a user sets `npm ci`. It works for their web
project. When they launch an agent on a repository without a lock file, the clone succeeds, the command fails, and the
agent never starts. There is one command for all repositories, and neither Settings nor the docs warn about this or show
how to write a command that skips other projects.

## Details

Checkout settings hold one command for all hosts and one per host, and nothing per repository
(`crates/farhelm-helm/src/checkout_config.rs`). `run_checkout_preparation` runs it in every new checkout and stops
before the agent when it fails (`crates/farhelm-supervisor/src/launch.rs:3014-3035`). The note says only that it runs in
each new checkout (`crates/gui/farhelm-gui/src/settings/checkout_field.rs:60-62`). The docs example is
`website/src/content/docs/docs/using/start-a-session.mdx:142`.

The smallest fix is words: say that the command runs in every repository and that its failure stops the launch, with an
example such as `[ ! -f package-lock.json ] || npm ci`. A command per repository, or starting the agent with a visible
warning, would remove the problem.

Confidence: confirmed from source.

Suggested bucket: `other`. The setting is optional, the failure is visible and a shell condition avoids it. It could be
`high`, since following the documented example breaks launches.

Possible cover: `R-5NQ1W` specifies one global command with overrides per host, and `R-20EX4` that a failed stage stops
later ones. Neither discusses a command that does not fit a repository.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.
