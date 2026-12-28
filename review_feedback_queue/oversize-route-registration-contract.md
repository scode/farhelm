# Oversize refusal still registers stream routes and BeginDownload can send an abort

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

The new contract overstates what a local size refusal guarantees. Moving all registration after sending to follow that
reading could lose early stream data.

## Details

### Source from `transport/l11`

Change under review: ffd4dd054175053545cfaa88c291be69e799f538

Location: `crates/farhelm-helm/src/client/CONTRACT.md:191`

R-T8BX6 says “before anything is registered or sent”. crates/farhelm-helm/src/client.rs:4301-4335 registers the terminal
before calling the shared request function so early frames have a destination. :4570-4604 registers upload progress
before that same check. Neither client method bounds its string inputs before registration. :3118-3154 checks size
before reserving writer space and registering the pending reply. Local failures remove the channel or retire the guard.
Further source check: client/downloads.rs:58-102 also pre-registers the stream, then propagates the local refusal
through ? with a live DownloadGuard. The drop cleanup at :137-152,221ff can enqueue AbortDownload although BeginDownload
was never sent. Scope the no-send guarantee to the oversized request itself. The test at :7759-7820 checks only the
eventual pending map and next frame. Narrow the summary to “before a pending reply is registered or the request is sent”
and preserve stream setup before sending. No leaked channel or user-facing failure established, and no reliance on an
HTTP endpoint accepting an oversized query.

Suggested bucket: other, contract accuracy only. Confidence: confirmed by source.

Possible cover: none

Proposed drop: none
