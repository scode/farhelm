# Answering Replace's question about approvals after a reconnect fails with connection numbers

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user presses Replace on a session that runs without approvals, on a host that asks before such launches. The question
opens, the laptop sleeps, and the connection comes back. The user picks the guarded answer. The session then shows:
"host 3 is not the connection this request was prepared against (it named connection 41, and this host is now on
connection 42): a retarget, an adoption, or a reconnection has replaced what answers on that host", and so on, ending in
"Re-read the host and try again". The app has nothing called that. Pressing Replace again works, and that is all the
message needed to say.

## Details

The text is the `Display` of `IncarnationStale` in `crates/farhelm-helm/src/precondition.rs:46-59`.
`replace_session_inner` checks it through `incarnation_holds` (`crates/farhelm-helm/src/sessions.rs`, about 5087).

In the app, `ask` in `crates/gui/farhelm-gui/src/session_list/replace_yolo.rs:189-265` reads the connection's number
when the question opens (206), and `guarded_create` (278 on) sends it with the answer. The question stays open across a
reconnect. When it is answered, the code checks that the session still has the same host and launch, and has a plain
sentence for that: "This session changed while the dialog was open. Try Replace again." (233). A changed connection is
not checked there, so it gets the helm's words. The answer that keeps running without approvals sends no number and is
not refused.

A fix uses a sentence of that kind for a changed connection, for example "<host> reconnected while this was open, so
nothing was changed. Try Replace again." Refusing is right, because the host could be another installation. The helm's
own sentence should lose its numbers as well.

Confidence: confirmed from source, not run. Suggested bucket: other, because nothing is lost and a second Replace works.
R-ENS24 specifies the refusal and not its words. This came from the whole-product user-experience review.
