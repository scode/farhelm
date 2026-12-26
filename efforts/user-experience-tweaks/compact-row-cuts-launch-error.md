# With Compact on, the end of a failed launch's reason is cut off everywhere it is shown

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user keeps the session list compact and starts a session that fails, for example because a shell startup file is
broken. The row shows an error icon. Hovering it explains the failure and then runs out of room partway through the
terminal's last lines, which usually hold the actual error. Hovering the status in the bar below the terminal gives the
same cut text, and the session's menu shows even less. Nothing says that turning Compact off shows the whole reason.

## Details

`ended_mark` (`crates/gui/farhelm-gui/src/session_list/row.rs:817-821`) gives the ended wording as
`HoverHelp::sentence`, which is short help: at most 280 px wide and cut at eight lines (`layers/tooltip.rs:1019-1023`;
`TOOLTIP_MAX_WIDTH` and `TOOLTIP_MAX_LINES` in `theme.rs:638-644`). The details bar shortens the words to one line and
uses the same help (`session_pane/details.rs:600-603`). The session menu's header allows four lines
(`components/menu_header.rs:159`).

The supervisor puts its own explanation first and then appends "; last terminal output: " with up to five lines or 500
bytes (`crates/farhelm-supervisor/src/service/launch_artifacts.rs:101-112`). With the explanation in front, the text can
reach about 700 characters. Noncompact rows wrap the whole text.

Fix: use the paragraph form of the help, which is wider and has no line limit, for an ended status that quotes the host,
both on the compact mark and in the details bar.

To verify, give a session a 700-character error and compare the tooltip with the noncompact row.

Confidence: likely. The limits and the message format are confirmed from source; that eight lines hold only about 360
characters is an estimate. Suggested bucket: `other`; turning Compact off shows everything, and the terminal may still
show the error itself.

Possible cover: R-AVV1M specifies the eight-line cut for short help and gives no reason. R-FPF2W says that in compact
mode the details "stay in accessible text and tooltips", and that the complete wording includes launch failure details,
which the cut goes against.

Found by the whole-product user-experience review. Source reading only; nothing was run.
