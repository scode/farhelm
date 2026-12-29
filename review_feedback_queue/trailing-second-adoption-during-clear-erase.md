# A second adoption during /clear can erase an already saved warning about a lost relay message

Reviewed commit: bd48358c9cc993da752c4446f8fe9bd45ee588b6

## TLDR

A message sent by another agent during /clear can disappear without the promised warning even after Farhelm saved the
loss. The new conversation leaves no reminder to check it.

## Details

Review messages-10/l11 at bd48358c9cc993da752c4446f8fe9bd45ee588b6 (adds recovery-list contract and handling to an
existing transient warning mechanism)

Static trace. A ready ACP run can be waiting for session/new while another agent's prompt queues
(crates/farhelm-supervisor/src/direct_agent/acp.rs:5823-5836,6519-6526 and runtime.rs:2237-2258,5001-5006). With the
opening saved but the queued prompt missing on reconnect, runtime.rs:2010-2044,2327-2349 records its loss and asks for
an urgent checkpoint. Let the host accept that checkpoint before the opening reply. The mark at 2384-2387 clears
unsaved_losses. On another adoption of that same pending clear, the warning survives in the old transcript, but
727-735,968 starts the repeat vector empty and 1942-1957,6390-6402 cannot reconstruct a saved loss as new. On success
2633-2649 drops the transcript and old list and repeats nothing. A viewer returning after the switch misses the warning
entirely. R-BWGME requires the warning to remain even though Up forgets the prompt. R-650Q4 only allows another
disconnect to lose notices before they are saved. Persist the recovery notices to repeat for this pending opening and
retire them when it settles. Check adoption of an accepted intermediate checkpoint before the answer, including a
supervisor restart.

Suggested bucket: other, missing diagnostic after successive reconnects. The clear itself is specified to remove recall
text. Confidence: confirmed by source, no execution.

Possible coverage: R-650Q4's unsaved notice exception does not apply after checkpoint acceptance.

Attribution and reachability refinement: fc7d5b67ee1118b15213df31c94cd708c86c87a6 introduced the transient repeat
vector. The reviewed commit changes the messages it repeats and explicitly requires retaining this warning once recall
is cleared. service/core.rs:2526-2565 accepts the relay because runtime.rs:3987-3999 reports Idle during an otherwise
quiet ACP clear. acp.rs:3561-3565 requires Phase::Ready for actual dispatch. runtime.rs:3416-3430 saves the list and
transcript without the repeat vector. runtime/tests.rs:7245-7311 delivers the answer to the first restored instance
without adopting that intermediate save.

### Related report from messages-3/l9

A prompt sent by another agent while a conversation is opening can go missing without any warning in the new chat, even
after Farhelm saved the warning.

Review messages-3/l9 at fc7d5b67ee1118b15213df31c94cd708c86c87a6 (#5464) introduced the transient repeat list.
Attribution clarified by history of repeat_recovery_warnings and the parent contract. This is a pre-existing gap in the
promise retained by the reviewed change. 8bf83ef567f1f359fd0ddcfab39a91f64626d4e1 revised R-BWGME and the lost-input
handling but inherited this behavior from its parent (runtime.rs:852,1830,2005). Retained in
5d8f9419e147966fd1994f6f55130ea92e91b1eb. bd48358c9c later added the list and explicit warning-only rule.

In crates/farhelm-supervisor/src/direct_agent, runtime/tests.rs:7245–7309 covers an opening that has not yet been
answered when a prompt is lost on reconnect. Follow the live-answer case with an intermediate checkpoint.
runtime.rs:6390–6402,2327–2349 recovers the missing prompt into the old transcript and sets aside the warning for the
pending clear. Lines 2010–2044 request an urgent save and 6804–6811 can publish it before the reply. After acceptance at
2383–2390 the loss is no longer unsaved. Reconnect again while still opening. Restore initializes the pending warnings
empty at 968, and recover_input cannot regenerate this saved loss (1942–1956,2009–2018). When the new conversation
opens, 2634–2649 replaces both list and transcript and repeats only the empty collection. No viewer need have attached
between reconnects. CONTRACT.md:2450–2455 requires the warning even though the new list excludes the prompt. Persist
warnings associated with this opening until it ends and check a second adoption from the saved intermediate state.

Suggested bucket: other, a rare missing diagnostic. The loss predates the second reconnect and the list is supposed to
clear. Confidence: confirmed by static source analysis.

Possible coverage: R-650Q4 at CONTRACT.md:1402–1406 allows warning loss before an accepted checkpoint, whereas this one
was saved.
