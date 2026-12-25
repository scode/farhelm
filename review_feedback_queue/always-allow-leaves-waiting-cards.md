# After Always allow, the next waiting card from the same host asks again without explanation

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Three agents on one host each ask to start a session, so three cards wait. The user presses "Always allow from
build-box" on the first. The next card opens in the same place, from the same host, asking the same thing and offering
the same Always allow button. The user has just said to stop asking. They conclude that the press did not work, press it
again on each card, or go looking in the settings.

## Details

Bucket: `other`. It costs a press per waiting card and some trust in the setting. Nothing is approved unseen.

`answer_approval` stores the host's permission and then takes only the entry that was answered
(`crates/farhelm-helm/src/approvals.rs:896-955`). A new request is checked against the permission when it arrives
(`approvals.rs:470-506`), and one already waiting is not checked again. The window builds the answers from the request
alone (`crates/gui/farhelm-gui/src/approvals/model.rs:1288-1345`), so the later cards offer the grant again. The helm
test `own_host_answer_grants_only_local_session_authority` pins that a second card stays.

A fix either settles the waiting requests that the new permission covers, or keeps them and says on each that the
setting is now on and this request was made before it. The second option should not offer the button again.

Confidence: confirmed from source.

Coverage: `R-J5RH7` ("Other cards already waiting from that host stay until they are answered") and `R-8W504` specify
the behavior. Neither gives a reason or says that the user need not be told, so triage should decide whether the
behavior or only the words should change. The website mentions it; the app does not.

From the whole-product user-experience review at the commit above. Source and contract reading only; nothing was built
or run. Line numbers are at that commit. Main at `f3cacd97a` still has the problem.
