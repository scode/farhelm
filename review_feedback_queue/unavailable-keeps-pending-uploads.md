# Keeping a late-paste warning alive can also keep unrelated queued uploads alive across an unavailable session

Reviewed commit: 4ef2ac63c64b516487d49fa5fc4c1cd44dff5372

## TLDR

Keeping a late-paste warning alive can also keep unrelated queued uploads alive across an unavailable session

## Details

### Source from `messages/l7`

Change under review: 0d4569fb32b50df6e7ec84cf1e90d5d9d7fc2b61

Location: `crates/gui/farhelm-gui/src/direct_agent/view.rs:2657`

Paths under crates/gui/farhelm-gui/src. Confirmed queue retention. Start Paste via file upload, then an ordinary paste
before the first answers. direct_agent/view.rs:6024-29 chains both. Closing marks only the ordinary paste cut off
(:6108), so going inert retains the entire chain (:2654-62). The earlier task still calls offer (:6297-99), which
reports refusal if still closed or admits the upload if live again (:5948-80). Even a later file-upload paste shares
this problem. Only the one matching ordinary paste checks text_only (:6219-23). Compare direct_agent/tests.rs:14494 with
two pending reads. Invalidate all pre-inert offers by generation while retaining the notification.

Suggested bucket: other, requires overlapping pastes and transition, user had requested the upload

Confidence: confirmed by source

Possible cover: none

Proposed drop: none
