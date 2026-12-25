# Replacing a running dev server starts the new one while the old one still holds its port

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A session runs a plain command such as `npm run dev` on port 3000. After changing its configuration the user wants to
run it again. Restart is greyed out and says to use Replace to start over. Replace starts the new server first and only
then stops the old one. The new server can find port 3000 taken and exit with "address already in use", or quietly
choose 3001, where the user's browser is not looking. The old server is then stopped anyway. Farhelm reports success,
because a session was created. Stop first and then Replace works, but nothing says so.

## Details

`replace_session_inner` in `crates/farhelm-helm/src/sessions.rs` awaits the creation of the replacement and only then
calls `finish_replacement` (5275-5385), which deletes the source (5318). The old program is therefore still running when
the new one starts, and its teardown gives it up to 5 seconds to exit (`KILL_GRACE`,
`crates/farhelm-supervisor/src/service/sweep.rs:102`). Any program that takes a port or an exclusive lock is affected.

What sends the user there is the reason shown for the greyed Restart: "this command isn't configured for Resume, so use
Replace to start over" (`crates/gui/farhelm-gui/src/session_list/restart.rs`, `NoResumeCommand`). The Replace question
(`session_list/replace.rs`) does not mention the order.

Possible fixes: for a running command session without a resume command, stop the source before starting the replacement,
and keep the ended source if the creation fails. Or offer a rerun of the command. Or at least have the question and
Restart's reason say to press Stop first.

Confidence: the order and the wording are confirmed from source. That a particular program meets the conflict is likely
and unverified. It depends on how quickly it takes its port compared with the old one's exit. Suggested bucket: high,
because this is ordinary use, the product directs the user into it and nothing explains the failure. Other is defensible
because Stop and then Replace works.

R-5ET5A requires the new session to be created before the old one is deleted, so that a failed creation leaves the
source untouched. That is a real reason for the order and may be meant to settle this, but the rule does not mention two
programs running at once, and its accepted gap is only about what becomes of the source after a failed removal. This
came from the whole-product user-experience review.
