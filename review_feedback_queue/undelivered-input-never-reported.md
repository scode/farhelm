# A supervisor can stop before it reports a terminal input failure

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The app now refuses oversized text pastes and keeps a warning when a terminal reports failed input. A supervisor that
stops before sending a report leaves no such evidence. Someone who reconnects may not know whether to resend a command.

## Details

Source review only. The frequency of lost input is unknown. Suggested bucket: `other`, since this needs an interruption
at a particular point in delivery.

At the reviewed commit, `crates/farhelm-supervisor/src/service/grid_stream.rs:1294-1307` reports lost confirmation, and
`crates/farhelm-supervisor/src/service/connection.rs:1363-1373` sends a detach. Neither can run once the supervisor is
gone. To check this case, interrupt a test supervisor while input is outstanding and compare what the program read with
what the window can establish. Distinguishing uncertain delivery from an ordinary disconnect would need evidence in the
window. A disconnect alone does not establish that input failed (R-48MNQ). Never replay input automatically.
