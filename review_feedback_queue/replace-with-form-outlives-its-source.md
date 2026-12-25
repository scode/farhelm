# The Replace with form keeps offering to replace a session that is gone

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user chooses Replace with on a slow host, changes the settings, types a first instruction and launches. After 20
seconds the form comes back, still filled in, saying that the host did not answer. The replacement then starts and the
old session goes, but the form does not notice. It still offers Replace. Pressing it answers "Not launched. no such
session on this host entry", which does not say that the replacement is already running. The same form is left behind if
the old session is deleted in another way while the user is filling it in. In that case the user still wants to start
the session, but the form cannot be turned into an ordinary launch, so they have to type everything again in a new one.

## Details

`crates/gui/farhelm-gui/src/launcher/view.rs:1384-1426` (the launcher's refusal check) handles a source that is busy but
not one that is missing. `replace_warning` (1468-1473) shows nothing when the store no longer holds the source, so the
only visible change is that the warning disappears. `launcher/request.rs:389-391` checks the source for Restart with
only. The mode of a launcher is fixed when it opens. I found no code that changes a Replace with draft to New.

The helm's refusal comes from `no_such_session` (`crates/farhelm-helm/src/sessions.rs:776-781`: "no such session on this
host entry") when the source left its cache, or from the live read in `replace_session_inner` (5070-5082: "this
session's own host no longer lists it, so there is nothing to replace").
`launcher/replace_with_tests.rs::a_refused_replace_with_falls_back_after_the_source_disappears` pins that the form stays
with "Not launched." and the refusal.

A fix has the form watch its source. When the source leaves the list, say "The session you were replacing is gone" and
offer to launch the same draft as a new session. After a timed-out Replace with, close the form and open the replacement
when it appears, or say that the replacement may already be in the list. The helm's words could be "This session no
longer exists".

Confidence: confirmed from source, not observed running. Suggested bucket: other, because it needs a slow host or a
deletion while the form is open, a second press does no damage, and what is lost is typed text.

No rule or queue item covers it. `slow-replace-opens-another-session.md` records which session opens behind the form.
This came from the whole-product user-experience review.
