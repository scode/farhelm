# An announcement can open after it expired or stopped applying, with no date on it

Reviewed commit: a81241ccde7526f6b3020e5624c9e9c6accffef9

## TLDR

Farhelm receives an announcement that is meant for a limited time, such as "updates are unavailable until tomorrow". The
user is busy and does not open it. A week later they restart Farhelm and the Announcements dialog opens by itself with
that text and no date, so they take it as current. The same happens with a notice meant only for a faulty version: if
the user updates before reading it, it opens after the update and tells them to do what they just did. The list of past
announcements under Help has no dates either, so last week's advice and last year's look alike.

## Details

`decode` in `crates/farhelm-helm/src/network_announcements.rs` (from line 156) skips an entry that has expired or whose
`min_version`, `max_version` or system does not match, and then keeps only id, title, body, detail and link. The
`announcements` table (`crates/farhelm-helm/src/announcements.rs:20-35`) and the shared type
(`crates/farhelm-proto/src/announcements.rs`) have no field for the expiry, the version limits or the time of arrival.
The pending list is every row that has not been shown (`announcements.rs:117-121`).

The dialog draws title, detail, body and link (`crates/gui/farhelm-gui/src/announcements.rs:324`, `card`). The helm
stores when an entry was dismissed (`shown_at`) and orders the history by it, but does not send it.

A fix stores the expiry and the version limits with the entry and leaves out of the automatic dialog and the bell what
no longer applies when pending entries are read. It also shows a date on each entry, at least the day it arrived. This
changes the helm's database and the type the app reads.

Confidence: both behaviors are confirmed from source. Not checked: whether the maintainer has published an entry with an
expiry or a version limit. Without one, only the missing dates affect users. Suggested bucket: `other`.

Possible cover: none that accepts it. R-SW54T (`CONTRACT/feedback-announcements-help.md`) says that an expired entry is
not enqueued and says nothing about one that expires while unread. R-CFCNH keeps queued entries available when checks
are turned off, which is another case.

This came from the whole-product user-experience review. It was read from source and not reproduced.

A release announcement names its version in the detail line, which helps with those only. R-DKAM9 lists what an entry
shows and accepts neither the missing date nor the display after expiry.
