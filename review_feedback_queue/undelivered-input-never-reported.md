# Farhelm knows that a paste or typing was not delivered, but the user sees only a brief reconnect

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user pastes a very large log into an agent. The terminal shows "Session unavailable — reconnecting", comes back a
moment later, and the paste is not there. They paste again, with the same result, and blame the connection. Nothing
mentions the 8 MiB limit or that the text can be uploaded as a file. On a badly overloaded machine a normal paste can
also be cut short in the same silent way, and the user may submit half a prompt. In both cases Farhelm knows what
happened and has a sentence for it, which never reaches the window.

## Details

Confidence: confirmed from source that the reasons are written and then dropped. How often input is cut short by a lost
connection is not established; the ten-second reply deadline as an everyday trigger is an inference. Suggested bucket:
`other`, since the text can be entered again and both triggers are uncommon. `high` is arguable, because a truncated
prompt can be submitted without notice.

The two sentences:

- `reserve` (`crates/farhelm-supervisor/src/service/grid_stream.rs:1147-1159`): "more than 8 MiB of input is waiting: a
  paste that large, or a program that is not reading its input". The limit is `MAX_PASTE`
  (`crates/farhelm-supervisor/src/hosts/terminal.rs:359`). The window has no size check of its own
  (`crates/gui/farhelm-gui/src/terminal/attached.rs:1678-1692`).
- `lost` (`crates/farhelm-supervisor/src/service/grid_stream.rs:1294-1307`): "the connection to the terminal host ended
  before it confirmed the input, so some of it may be lost". This follows a lost connection between the supervisor and
  the process that holds the terminal. That process also drops input the program had not yet read.

`crates/farhelm-supervisor/src/service/connection.rs:580-597` and `:1363-1373` send either one as a detach that reads
"terminal input failed: …" with the code `Other`. The window's client recovers from `Other` by itself, writes the reason
to a debug log and attaches again (`crates/farhelm-helm-client/src/terminal.rs:880-883`).

Fix: give an input failure its own detach code, keep reconnecting, and show a notice that outlives the reconnect, such
as "Some of what you typed or pasted may not have arrived. Check before sending." Refuse a paste over the limit in the
window before sending it, naming the limit and Paste via file upload. If the supervisor itself stops, nobody is left to
send the reason, so that case needs the window to know what was still unconfirmed.

Possible cover: R-CR6XP and R-25WX5 (`crates/farhelm-supervisor/src/grid/CONTRACT.md`) specify the bound and that a
failure ends the attachment. R-0XTY9 says that input of unknown fate "is reported, never resent", and the report does
not reach the user. R-48MNQ forbids a red banner for recoverable drops and does not speak of lost input. The plan
`hosts-reconnect-with-reasons` puts a reason on the card only for an attempt that never attached, so it does not cover
this.

This came from the whole-product user-experience review, by source reading only.

The limit also applies when a program has stopped reading and earlier pastes still wait. The reconnect card's fixed
words blame the connection (`crates/gui/farhelm-gui/src/terminal/chrome.rs:52-56`), and attaching again loses the
reading position. The refusal of a large paste should offer Paste via file upload. To verify, paste 9 MiB. R-FV73M also
specifies the bound, and R-0GZCQ requires a concrete error for a failed operation.
