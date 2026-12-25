# A host that needs more than 20 seconds to check can never be set up or updated

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user adds a small or distant machine that answers slowly. After 20 seconds Farhelm says that the check did not finish
and to try again. The check goes on in the background and may succeed, but its result is never shown and nothing says
when it ended. Trying again starts from the beginning with the same limit. On a machine that is always that slow the
user can press the button for ever. Update, Re-run and Uninstall behave the same.

## Details

The three planning replies in `crates/farhelm-helm/src/provisioning/http.rs:195-335` are bounded by `HOST_REPLY_BOUND`
(20 seconds). The comments there say that a late plan 'is retained but never confirmed'. A check runs several remote
commands one after another, each with its own limit of 15 or 30 seconds, so their sum can pass the bound while each is
within its own. Every new request makes a new plan and does not look for the earlier one.

The wait for one of the four check places also counts. A check that finds a supervisor already running does add the host
late; the others are lost.

Verify: use a backend whose inspection takes 25 seconds. Fix: let a new request for the same host pick up the running or
finished check, or keep waiting with a visible 'Still checking'.

Suggested bucket: `high`, because it needs an unusually slow host, but that user has no way to complete the action from
the app.

Confidence: Confirmed from source for the limit, the discarded plan and the fresh start. How often a real host needs
more than 20 seconds, and how much an open SSH connection saves on the second try, was not measured.

Possible cover: R-MBSGY and R-WWEPC specify the late result and the shared places. Neither accepts a check that can
never finish for the user. `host-commands-do-not-wait.md` limits how many hosts Update all plans at once, which removes
only the wait for a place there.

From the whole-product user-experience review at the reviewed commit. Source reading only; nothing was built or run. The
code on the main branch of 2026-12-24 still behaves this way.
