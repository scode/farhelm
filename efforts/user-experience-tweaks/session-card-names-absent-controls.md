# The card over an unavailable session names Retry, Adopt or Take over but offers none of them

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user opens a session whose host has a problem that only they can fix. The card tells them to choose Retry, choose
Adopt from this host's menu, or use Take over in Hosts. None of these is on the card, and nothing on it opens Hosts. For
a duplicate host it says only "then choose Retry", without saying where. The user has to know that Hosts exists, open
it, find the host and open its menu.

## Details

Bucket: `other`. These states are uncommon, and the controls do exist in Hosts.

The card takes its explanation from `phase::remedy` (`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, line 690),
whose sentences were written for the Hosts panel. Line 714 says "Choose Adopt from this host's menu", line 718 "Use Take
over in Hosts", lines 728 and 730 "then choose Retry", and line 734 "Choose Retry from this host's menu to reconnect".
The card (`crates/gui/farhelm-gui/src/session_pane/unavailable.rs`, drawing code from about line 389) adds only Resume,
Sign in, and Open Host settings, the last for a changed identity on an editable SSH host only (`fixed_in_settings`,
`crates/gui/farhelm-gui/src/hosts/identity/phase.rs`, line 674).

One further sentence of this kind, for a failed deletion of a session's own sandbox or container, was fixed by the plan
`session-pane-cards-offer-help`. For a sandbox or container that stands on its own in Hosts, the card still says "Choose
Retry to try deleting it again". The plan `plans/queue/host-settings-keep-edits.md` (PR 2) rewords the identity and
duplicate advice but keeps "from this host's menu". R-9BKQW lists messages that get a button and names only the changed
identity here; it doesn't say that the others are fine without one.

A fix: give the card one button that opens Hosts at this host whenever the remedy names something there, and name the
place in every such sentence. Confidence: confirmed from source.

This came from the whole-product user-experience review. It was read from source and not reproduced.
