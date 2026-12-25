# A managed checkout on an offline host says "Resolving checkout folder…" for ever

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user's build machine is off. They open New, pick it, choose Managed checkout and a repository. The Folder line says
"Resolving checkout folder…" and stays that way for as long as the form is open. No question was sent to the host, so
the line can never finish. Only a press of Launch says "Choose a connected host before launching". A connected host that
Farhelm has not verified yet behaves the same way, and there too only Launch gives the reason.

## Details

`checkout_host` (crates/gui/farhelm-gui/src/launcher/view/checkout.rs:281) gives nothing unless the host is connected
and identified, so `preview_key` (line 367) is empty and no preview is requested. `checkout_folder_detail` (line 1072)
treats a missing answer as pending and draws "Resolving checkout folder…" (line 1110). `checkout_wake_notice` (line 801)
gives an explanation only for a host that a launch can wake. The footer says "(preview pending)" for the same reason
(`checkout_summary`, lines 1141-1156).

A fix shows why nothing is being asked whenever there is no request to send: "buildbox is not connected. The folder is
chosen once it is", or the existing words for a host that has not been verified. "Resolving checkout folder…" then stays
for a request that is out or about to be sent.

The queue entry `failed-checkout-preview-says-wait.md` covers a lookup that was sent and failed, and its planned fix
does not change this state. R-KBF6F asks for "a pending or error state while no path is available", and R-Q2JT9 covers
only hosts that offer Resume.

Confidence: confirmed from source; not run. Suggested bucket: other, because Launch gives the true reason and nothing is
lost.

This entry came from the whole-product user-experience review.
