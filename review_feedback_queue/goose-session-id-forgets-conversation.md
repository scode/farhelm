# Entering a session ID for Goose in Restart with silently gives up the session's known conversation

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A Goose user can switch a session to another conversation by typing its ID in "Restart with...". Farhelm forgets the
session's current conversation at that moment. If the ID was mistyped, or belongs to a conversation started outside
Farhelm, Restart is unavailable afterwards and the earlier ID is shown nowhere. For OpenCode the same field warns about
this. For Goose it says nothing.

## Details

Farhelm clears the known conversation when an ID is named for Goose
(`crates/farhelm-supervisor/src/service/core.rs:13974-13997`; the Goose case is defined in
`crates/farhelm-proto/src/launch.rs:793-811`). It comes back only when the start itself fails, and not when Goose starts
and then exits because the ID is unknown. A Goose conversation that began outside Farhelm has no reporter saved in it,
so Farhelm never learns about it.

The warning beside the field is chosen in `crates/gui/farhelm-gui/src/launcher/view/more_options.rs:107-133`. For
OpenCode it reads "Farhelm won't be able to track this conversation when you enter an ID manually, so Restart won't be
available later." Goose gets no line. The Goose guide does state the limits, under "Restart and Session ID".

After a wrong ID, the greyed Restart says Farhelm never captured this session's conversation, which is also untrue. The
queued finding about withdrawn conversations being called never captured has the same words from other causes.

To verify, use Restart with on a Goose session that has a working Restart and enter an ID that does not exist.

Fix: show a line at the field for Goose: Restart will work later only for conversations that were started in Farhelm,
and the current conversation will be forgotten. Show the current ID there, so that the user can return to it.

Suggested bucket: other. It concerns one agent and an optional field, and Goose still has the conversation. Confidence:
confirmed from source for the clearing and the missing warning; likely for the mistyped ID, assuming that Goose exits on
an unknown one.

Possible cover: R-WZ2W2 specifies the clearing and accepts that a Goose conversation started outside Farhelm is not
captured. R-MMHAC gives the reason for clearing. Neither mentions the missing warning.

Found by the whole-product user-experience review of the commit above, by reading source and rules; nothing was run.
