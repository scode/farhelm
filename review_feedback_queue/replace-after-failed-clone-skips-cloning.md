# After a failed clone Farhelm recommends Replace, which starts the agent in the empty folder

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user starts a session on a new managed checkout and the clone fails, because the network dropped or the host has no
GitHub sign-in. The session shows an error, Restart is unavailable, and its explanation says that Replace starts the
session over with the same settings. The user fixes the network and presses Replace. The agent now runs without an
error, but in the empty or half-made folder, because Replace does not clone again. The old session, whose terminal held
Git's error, is gone. The action that would clone again is Clone, and nothing says so.

## Details

Restart is refused because no conversation was captured. `offer_clause` and `not_captured_clause`
(`crates/gui/farhelm-gui/src/session_list/restart.rs:176-291`) end that reason with "Replace starts the session over".
The Replace question (`session_list/replace.rs:71` and `:109-113`) says "a fresh session with the same settings takes
its place" and that the launch failed. Neither knows that the checkout is unfinished.

The helm's Replace copies `source.cwd` (`crates/farhelm-helm/src/sessions.rs:5190`) and sends `github_checkout: None`
(`:5222`). The supervisor requires a finished preparation only of the session that made the checkout; a second session
in the folder may use incomplete contents (`crates/farhelm-supervisor/src/service/core.rs:13445-13460`). Clone of such a
session starts a new checkout of the repository (`R-KEN4X`).

Other ways to the same result: the user presses Stop during a slow clone, after which the row reads as an ordinary
stopped session, because `observe_entry` skips the unfinished-checkout message for a requested stop
(`service/status.rs:946`); the host reboots during the clone, where the recovery card's own button is Replace
(`session_pane/card.rs:281-298`); or the post-clone command fails, and Replace starts the agent without running it
again. Replace with keeps the folder too and says "The replacement keeps working in it, with its changes"
(`launcher/view/checkout.rs:890-894`).

To verify, follow those lines. A fix makes the supervisor report that the session's checkout did not finish. Restart's
reason then names Clone as the way to try again, and Replace either asks for a new checkout or says plainly that the
folder is unfinished. A better sentence for the user already exists in `launch.rs:2943-2968`, but restarts are refused
before it is reached.

Confidence: confirmed from source. What Git leaves in the folder depends on the failure and was not checked.

Suggested bucket: `high`. Failed clones are ordinary, the app's own advice leads to an agent in the wrong place, and the
evidence is removed. It is not `highest`, because nothing the user owns is lost.

Possible cover: `R-ZBF54`, `R-J31VM` and `R-FHFW5` specify that Replace keeps the folder, and `R-9MZ90` forbids
automatic repetition. None accepts this result. The filter "Work continued in a checkout whose preparation was killed
partway" is about later cache cleanup and does not match.

This came from the whole-product user-experience review, by reading source. Nothing was run. The defect is still there
on main at f3cacd97a.

The replacement borrows the checkout and has no duty to prepare it
(`crates/farhelm-supervisor/src/service/status.rs:812-814`), so it reports no error either. The agent may then begin a
new project in the empty folder. The host stores how far the preparation got, but nothing was found that passes this to
the app. The card of the failed session says "Choose Replace to continue", which leads the user here.

A clone that the user stopped reaches the same state. R-8885F and R-ZKTPS cover the words for it, "stopped by user".
