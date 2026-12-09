# A waiting alert counts attention only from when the helm processed the listing, not from when the wait began

Reviewed commit: 1792b8d4e730c4bc132639fd56f6b0eae9ba99ed

## TLDR

R-Q43TG promises that attention counts "from the moment the wait began, the 3-second settling time included". The helm
counts it only from when it finished processing the first listing that showed the session waiting, which can be up to
about 30 seconds after the question appeared on a busy host. Typing into the session in that gap does not withdraw the
waiting alert.

## Details

Bucket: `other`. From the trailing review of `b2d540a8..0707b891` (run bfc60e63-3574-41fe-ad2f-3f5afa0bed46). The
section below is the reviewer's record, copied from its findings log; line numbers are against the reviewed commit.

### A waiting alert counts attention only from when the helm processed the listing that first read Waiting, not from when the wait began.

Reviewer record `c05/f1` (finding); location: crates/farhelm-helm/src/manager.rs:5882.

Reviewed commit: 1792b8d4e730c4bc132639fd56f6b0eae9ba99ed

The spell's start, `Settled::since`, is the `now` passed to `Policy::observe`, which is `tokio::time::Instant::now()` at
manager.rs:5884. That is read after `refresh_once` returns and after `publish_refresh`, not when the listing was
requested (`refresh_started`, manager.rs:5790) or when the host saw the wait. `Attention::withdrawn_since_start`
(ntfy.rs:591) drops an alert only for a record at or after `started_at`. Terminal input goes to `note_attention` with
`Instant::now()` at the time of the frame (attention.rs:148), so any key, text, paste or click frame between the wait
appearing and the end of that processing counts for nothing. The GUI's `interaction` signal is gated on the row reading
as waiting, which comes from the same publish, so in practice only terminal-socket input falls into this window. The
window is the time between the screen change and the helm's processing of the first listing that shows it: normally
sub-second, larger on a loaded host. R-5M4P1's accepted gap covers the alert being late ("the 3 seconds count from when
the helm sees the wait"). It does not cover attention being ignored, and R-Q43TG and the INTERNALS text ("the spell's
first Waiting reading") do not say that attention before the helm processed the reading is lost. To verify: follow
`since` from manager.rs:5882-5888 into `Alert::started_at` and `withdrawn_since_start`. Possible fixes: pass
`refresh_started`, the moment the listing request began, as the observation time used for `since`, which only makes
withdrawal more generous (the settling check would need the same care); or state the gap in R-Q43TG.

Reviewer's suggested bucket: other. It is a narrow window that grows only under the already-accepted late-observation
conditions, and the cost is an extra alert, not a lost one.

Confidence: confirmed for the timing in source; how often users act in that window is not established.

proposed_drop: none

possible_cover: none
