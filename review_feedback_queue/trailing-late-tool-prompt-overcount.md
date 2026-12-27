# Late completion of a form’s only tool can count a quiet turn end as new output and then overcount the next prompt

Reviewed commit: 321b64b0c854ecd1680cb144e5bc37ba4b3361bf

## TLDR

While reading earlier messages, a user can get a new-line alert for a quiet completion and see an extra line still
counted after the next prompt replaces it.

## Details

Source and contract review through `a0074f6bfa0191327f5153bc9e35a56e26375e58`. Check the location there as well as at
the cited change. The line numbers can differ.

Reviewer record `history-2/l2` at `crates/gui/farhelm-gui/src/direct_agent/transcript.rs:1421`.

Source analysis only. In crates/farhelm-supervisor/src/direct_agent/acp.rs:3561-3589,4977-4992 a normal end cancels
outstanding calls but remembers them for late reports at 4867-4889. For a settled form's sole call, with no reply, the
cancelled call still counts as work. A later successful finish with no content or locations makes it disappear
(crates/gui/farhelm-gui/src/direct_agent/transcript.rs:302-309,1302-1316,1484-1486).
transcript/work.rs:207-211,308-310,373-401 now emits an empty end. transcript.rs:1586-1609 adjusts for the removed work
only, since projected_len explicitly excludes empty ends at 2267-2276. The +1 at 1421 ran before the completion existed,
yet the next prompt still subtracts 1 at 1202. Compare the visual count less fold_rows at each transition. Include
changes to empty-end visibility in the adjustment when an existing call changes classification, or exclude quiet rows
consistently from the view's count including trims. Correction after comparing parent work.rs:311–321: the overcount
already existed because the parent kept the end and counted it as new output. This is an incomplete fix. The unpaired
decrement is new, and the same overcount now persists even though the row is gone. The reverse path is a regression
relative to the parent when the reader was already away at turn end. A normal quiet end now adds +1 to fold_rows, then a
late completion with content restores the work header and removes the quiet row. work_stretch (transcript.rs:1884–1893)
excludes the finish, so the +1 for restored work leaves an extra +1 for a vanished row. The next one-line prompt can go
uncounted. Additional source validation: acp.rs:4422-4431 links a running call to the form, acp/elicitation.rs:1020-1024
carries the ID on settlement, acp.rs:4600,4721-4723,6321-6326 accepts completion on the same ended ID. GUI
direct_agent/view.rs:9462-9473,9514-9529 subtracts fold_rows while scrolled up. With a closed one-call group, one header
becomes one quiet end, zero net visible change but fold_rows falls by one. Conversely a late finish with content can
restore the group and take a quiet end away, depressing the count by one until reset. tests/questions.rs:2202-2214
finishes the call before turn end and adds another call even in the “alone” case. transcript/work.rs:1969-2010 generates
no form settlements. Check both directions with no other work and the reader away from the bottom.

Suggested bucket: other, minor incorrect unread count.

Confidence: confirmed by source for that supported late event ordering, frequency unknown.

Possible cover: R-Q76YA, R-F20D9 require quiet settlement and form regrouping to count as nothing.

Proposed drop: none Interface comparison: work-1/l11 and work-2/l9 involve a nonfinish with no group measurement at all.
This record involves a finish where measurement runs but excludes the quiet end. Fixing nonfinish measurement alone does
not resolve it.
