# Dismissed update reminders return after reopening Farhelm, although the button promises otherwise

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

A user deliberately keeps a host on an older version. They press × on the reminder, whose help says "Hide optional
updates until another host has one or Farhelm updates". The next morning they open Farhelm and the reminder is back,
although neither has happened. They dismiss it again every day.

## Details

The help is at `crates/gui/farhelm-gui/src/session_list/attention.rs:775-782`. The comment above it defends the words
for a helm on another build only. The dismissal is kept in memory of one UI session, so quitting and reopening the same
version clears it, and so does a reset after a lost connection.

To verify, dismiss the reminder and start a new UI session in the attention tests. The small fix is to say "until you
reopen Farhelm or another host has one". Saving the dismissed set would keep the present promise.

Confidence: confirmed from source. Suggested bucket: `other`: it is one press on an optional reminder, and it affects
people who turned automatic updates off or whose host was not updated.

Possible cover: R-M8TK3 (`CONTRACT/hosts-ui.md:834-839`) specifies that a restart shows the reminders again. It gives no
reason and does not mention the button's words.

This came from the whole-product user-experience review. It rests on reading the source and the rules; nothing was built
or run. Main at `f3cacd97a` still behaves this way.
