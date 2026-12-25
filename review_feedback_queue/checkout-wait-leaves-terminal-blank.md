# A second checkout of the same repository waits its turn in a blank terminal

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts two or three agents on one large repository, each in its own new checkout. The first terminal shows Git's
progress. The others stay completely empty until the first has finished, which can take minutes, and their rows soon
read Idle, as if the agent were done. If the first is waiting for a password and the user has moved on, the others wait
for ever and nothing points back to it. Even a single launch can sit blank while Farhelm prepares a ready checkout in
the background. It looks like a broken launch, so users may delete the session.

## Details

Farhelm prepares one checkout of a repository at a time on each host. `clone_from_repo_cache`
(`crates/farhelm-supervisor/src/launch.rs:3232-3268`) takes the cache lock before it starts any Git command, and
`PreparationLock::acquire` (`:3498-3505`) blocks without a time limit. Nothing is printed before or during the wait. The
background builder of ready checkouts holds the same lock, for up to its ten-minute deadline
(`service/spare_builder.rs:321-336`). A launch that can use a ready checkout does not need the lock. One started soon
after another, while the replacement is still being built, does.

The session's row does not help. The waiting terminal never changes, so `generic_reading`
(`agent_kind/screen_reader.rs:462`) moves it from Running to Idle after a few quiet samples, and the readers for Claude
and Codex fall back to it while there is no input box. An agent in the Farhelm interface shows only "Starting…".

Fix: try the lock without blocking first. If it is held, print one line before waiting, for example "Farhelm: waiting
for another checkout of owner/name on this host to finish.", and mention that the other session may be asking for a
password. In the Farhelm interface the line would show as a startup notice.

To verify, hold the lock in the setup of `concurrent_checkouts_serialize_cache_fetch_and_copy` and read the second
terminal.

Confidence: confirmed from source for the silent wait without a limit. How long it lasts in practice was not measured.
Suggested bucket: `high`, because several agents on one repository is a core use and a blank terminal reads as a
failure. `other` fits if the wait turns out to be short once ready checkouts exist.

Possible cover: R-BH3YR says that checkouts take turns, R-HECCG that there is "no timeout or fallback", and R-3FFNQ
states a known gap that a launch "may wait for background cleanup". They cover the wait, not the silence. R-20EX4 runs
the stages visibly "so progress, authentication prompts and failures are visible", which this goes against.

Found by the whole-product user-experience review. Source reading only; nothing was run.

The launch looks for a ready spare checkout before it waits and does not look again afterwards. Looking again would let
it use the one that was just made. The background job that holds the lock is `spare_build.rs:87-113`. The only status
line in this part of the code is on another path (`spare_take.rs:89`).
