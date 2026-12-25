# A host that is off reads a calm "Connecting" for over three minutes

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user opens Farhelm in the morning with the VPN off. The remote host's icon shows a quiet dot and says "Connecting".
The attention list does not mention the host. The user takes it for a slow connection and waits. Farhelm knew after 20
seconds that the machine did not answer, but it makes seven tries before it says so. After more than three minutes the
host turns amber, reads "Unreachable, retrying" and appears in the attention list. A host that drops while in use goes
through the same period.

## Details

Suggested bucket: `high`. The harm is moderate and the situation is very common: every start with a machine off or a VPN
down.

`connect_phase` (`crates/farhelm-helm/src/manager.rs:5495-5610`) publishes "Connecting" for every attempt of the series
and carries the previous error with it; "Unreachable" follows only after the last (5304-5318). The waits are 1, 2, 4, 8,
15 and 30 seconds (120-127), and each silent attempt takes 20 seconds (205). In the app the words and tone look only at
the phase (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, about 43-74), and the attention list has nothing for a
connecting host (`crates/gui/farhelm-gui/src/session_list/attention.rs:316-358`). The failure shows only in Hosts with
Details on and in the small line of a session's card. A host that refuses at once takes about a minute.

Fix: once an attempt of the current series has failed, say so in the words and tone, for example "Not responding,
retrying", and list the host for attention after the first full timeout or two. The timing of the retries can stay.

Confidence: confirmed from source.

Possible cover: R-9Z36J says that a connecting host needs no attention row and gives no reason. R-FAQTN keeps ordinary
retries free of the light cue and the amber edge. Neither accepts that a known failure is presented as an ordinary
connection in progress. A fix touches both rules.

This came from the whole-product user-experience review at the reviewed commit. It rests on reading the source; nothing
was built or run.
