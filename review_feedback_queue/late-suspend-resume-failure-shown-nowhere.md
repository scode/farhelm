# A Suspend or Resume that fails after 20 seconds shows no error anywhere

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user suspends a sandbox at the end of the day so that it stops costing money. The session says "Suspending…". If the
provider is slow and then fails, or does not finish within Farhelm's own 60-second limit, the mark disappears and the
session looks as it did before. Nothing on the session, in Hosts or in the notices bell says that the Suspend failed.
The sandbox keeps running and billing, and a user who looked away believes it is suspended.

A Resume that fails late behaves the same way: "Resuming…" can show for two minutes and then turn back into "Suspended"
with no reason.

## Details

Bucket: `high`. The failure is silent, on an action whose purpose is to stop a cost. It needs a provider that is slow
and then fails, which is occasional.

`bounded` (`crates/farhelm-helm/src/tensorlake/lifecycle.rs:86`) answers 504 at 20 seconds while the change goes on.
`transition` (`lifecycle.rs:203`) allows 60 seconds for a Suspend and 120 for a Resume, so its own sentence "Tensorlake
did not finish suspending this host within 60 seconds; try again" always comes after the reply and reaches only the log.
The outcome is published on the host's entry only for a Resume that carries a request tag (`record_wake`,
`lifecycle.rs:119`), which only the launcher sends. The Suspend and Resume of a session and of Hosts are untagged
(`crates/gui/farhelm-gui/src/session_list/environment.rs:766` and `:780`).

The window forgets the 504 (`session_list/environment.rs:814` for a session, `hosts/lifecycle.rs:289` for Hosts),
because the pushed host state is expected to show how the change ended. It does not show a failure: after a failed
Suspend the host reconnects and reads as connected, exactly as before the click. A suspended host keeps a reason only
when Tensorlake itself reports a failed resume. The same holds for the marked sessions' Suspend and Resume, by the text
of R-KS7NC; that route was not traced.

Rules: R-SQRNA (`CONTRACT/tensorlake-hosts.md`) and R-7K26T (`crates/farhelm-helm/src/environment/CONTRACT.md`) specify
that the late reason reaches only the log. Neither calls it accepted or says why. R-BN33Z gives as its reason that the
outcome "already lands in the pushed host state", which does not hold for the failure or its reason. R-0GZCQ
(`CONTRACT/global.md`) asks for an error for every failed operation. A fix changes R-SQRNA and R-7K26T.

Fix: keep the last failed Suspend or Resume on the host's entry, as the tagged Resume already does, and show it on the
session that asked and in Hosts until the next lifecycle change. The notices bell is the other candidate.

Verify: a helm test that holds a Suspend past the bound, fails it, and looks for the reason in the pushed host entry.

Confidence: confirmed from source; no slow provider call was observed. Found in the whole-product user-experience
review.

For a container the change first inspects the container over SSH, with a limit of 30 seconds
(`crates/farhelm-helm/src/environment/podman.rs:32` and 938-953), before it publishes that anything is under way. On a
machine that does not answer, the user is therefore told that the work carries on when nothing was tried. That check
needs a limit below 20 seconds.

A container can also show an older reason. The reason on the host comes from `StoppedEpisode.failed` in
`crates/farhelm-helm/src/manager.rs`. Only the automatic start sets it (5438), and it is cleared when the host connects
or is suspended (5101, 5343). A failed Resume by the user neither sets nor clears it, and
`crates/gui/farhelm-gui/src/hosts/identity/phase.rs:463` draws whatever is there as "Start failed: ...". The user then
works on a problem that may already be solved. A fix lets `perform`
(`crates/farhelm-helm/src/environment/lifecycle.rs:148-212`) record the newest result in that same place.

In Hosts, the row's words and color (`words` and `tone`, `crates/gui/farhelm-gui/src/hosts/identity/phase.rs:67` and
148) ignore a failed resume. The attention list does say "Resume failed", but it is hidden while Hosts shows. R-XZHA5 is
another rule that specifies the log as the only place and gives no reason. The launcher's own Resume, which reports its
result (R-H63QD), is the model to follow. The plan `deletes-finish-or-say-why` leaves Suspend and Resume out.
