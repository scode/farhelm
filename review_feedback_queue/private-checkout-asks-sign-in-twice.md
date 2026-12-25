# A new private checkout asks for the GitHub user name and token twice

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

You launch an agent on a new checkout of a private repository, on a server where Git has no saved sign-in. Git asks for
your user name and a long token, which it does not show. The download runs, and then the same two questions appear
again. Nothing says that the first answer was accepted and a second step needs its own, so the token looks rejected. It
happens at every new checkout there, and a slip at either prompt ends the launch.

## Details

`clone_from_repo_cache` (`crates/farhelm-supervisor/src/launch.rs:3232-3268`) contacts GitHub twice: `init_and_fetch`
(`:3273-3302`) fetches into the host's repository cache, and `git clone --reference <cache> --dissociate -- <url>`
(`:3258-3262`) contacts the same address for the checkout. They are separate Git processes with `GIT_TERMINAL_PROMPT=1`
(`git_preparation_command`, `crates/farhelm-supervisor/src/launch.rs:3119-3127`), nothing carries the answer from one to
the other, and nothing is printed between them. When an existing cache's fetch fails, it runs again in a fresh cache
(`crates/farhelm-supervisor/src/repo_cache.rs:83-114`), which can ask another time. A failed stage is final for that
session (R-9MZ90). Background preparation cannot prompt, so such a host never has a checkout ready.

Fix: share one short-lived, in-memory credential helper between the two commands of a launch, or clone from the freshly
refreshed cache and set the origin afterwards so that GitHub is contacted once. At the least, print a line before each
step saying what it is and that GitHub may ask again.

Confidence: confirmed from source for the two authenticated commands; likely for the two prompts, which rest on Git's
normal behavior without a credential helper and were not run. Suggested bucket: `other`: answering twice works, and a
credential helper or a token chosen in Farhelm avoids it. Possible cover: R-V7A8S (refresh the cache, then clone from
GitHub using it), R-TJCEE and R-20EX4 (prompts stay visible) specify the steps; none accepts asking twice.

This came from the whole-product user-experience review at the reviewed commit. It was read from source; nothing was
run.
