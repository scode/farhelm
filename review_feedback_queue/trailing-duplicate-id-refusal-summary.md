# The duplicate-ID summary omits what a session refusal must say when no holder is confirmed

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

A reviewer following the short rule could accept a refusal that shows the ID and sends the user to Hosts without saying
what it matched.

## Details

Review report identity-3/l8 on 494f4e6eed221c4a42c4adc30910f3ce13f2f722

CONTRACT/hosts-connection.md:100–106 requires “Name only a confirmed current holder” and “show the escaped ID (R-ZTSHZ)
and point to Hosts in the main window.” A session refusal reading “Farhelm ID conflict for [escaped ID]. See Hosts in
the main window.” names no holder and meets those requirements, but lines 582–586 require “Say ‘another entry’ if the
current holder can’t be confirmed” and separate raw values rendered in a HostSentence. That is an ordinary case, not a
narrow exception under R-765KA. Scope the two-SSH advice with “On those surfaces” at line 101. Replace the sentence
spanning 102–103 with “Uninstall, session and checkout cache refusals and container checks carry raw values separately,
show the ID once in a HostSentence with spaces escaped (R-ZTSHZ), say ‘another entry’ for an unconfirmed holder and
point to Hosts in the main window.” This preserves the detail and the Dec 31 decision in spec-lore/HISTORY.md:48–50. The
shipped shared sentence already gives the fallback.

Suggested bucket: other, spec review coverage only

Confidence: confirmed by source and contract comparison.

Possible cover: R-TDJDG covers raw fields, but does not prescribe the unconfirmed wording.

Proposed drop: none
