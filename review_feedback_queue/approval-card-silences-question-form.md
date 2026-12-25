# A question form ignores its buttons while an approval waits, without saying so

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

The user is filling in an agent's question when an approval card from this or another session appears in the corner.
They want to finish the form first and click Submit. Nothing happens. Enter, Decline and Cancel question do nothing
either, although all of them look normal. The form works again only when the unrelated card has been answered, and
nothing on screen connects the two.

## Details

`act_clicked` and `advance` go on only if `dock_ready` passes
(`crates/gui/farhelm-gui/src/direct_agent/view/question_dock.rs:916-950` and 1052-1081). It asks `ask_uncovered`, which
is false for as long as an approval card waits (`crates/gui/farhelm-gui/src/direct_agent/view.rs:4526-4532`). The
buttons are drawn as busy only while an answer is on its way or the connection is down (`question_dock.rs:1896`), and
`note`, `problems` and `dock_keys` have no words for this case.

The permission request bar had the same problem and it was fixed on the maintainer's wish: its buttons are dimmed and it
says `Answer the approval above first` (`ASK_BLOCKED_TEXT`, `crates/gui/farhelm-gui/src/direct_agent/view.rs:1279`,
R-N40W8). A fix would do the same in the form's footer, for the buttons, their help and their spoken names. The plan
`permission-request-blocked-reason.md` changed the permission bar only.

Confidence: confirmed from source. Suggested bucket: `other`, close to `high`: a main button that does nothing for as
long as the card waits is a bad failure, but the card is in view and the combination is uncommon.

Possible cover: R-WSGMQ says that a form 'takes no Submit, Decline or Cancel question' until all cards are gone. It
doesn't accept that this is silent.

This comes from the whole-product user-experience review of the reviewed commit. It was read from source and nothing was
run. The code concerned is unchanged on main at `f3cacd97a`.
