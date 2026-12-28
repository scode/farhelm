# The marked Suspend summaries point readers to the wrong feedback when listing fails during the check

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Following the short rules could replace the reason on each marked session with a single notice when Farhelm cannot read
the session list.

## Details

### Source from `bulk-actions/l7`

Change under review: 20e74dede443cbd4aa210371b35380d3f545ce1d (row obligation), extended by
f3e61d9672b95e4df698bacce3b78860d760eee3 (window notice)

Location: `CONTRACT/session-list.md:67-70`

Compare CONTRACT/session-list.md:67-70,80-82 with :475-478 and CONTRACT/destructive-consent.md:69-72 with :374-377. Fail
the listing while a marked Suspend is checking activity. R-G7ACS's summary calls for a window notice after the check and
does not name this reversal. R-KS7NC's summary omits the obligation to explain on still-marked rows, including when
Hosts opens. Even applying R-87FAP as well would add the notice that the detailed rules replace. Name the row-only cases
in both summaries or explicitly point to these cases. This is a contract issue, not a claim the current GUI sends the
wrong notice.

Suggested bucket: other, contradictory guidance for future changes. Confidence: confirmed from rule text.

Possible cover: none

Proposed drop: none
