# Host Close can regain focus during a switch save and discard a hidden endpoint after the reply

Reviewed commit: 980938f5ae61e017e233d779d4714804287c4a66

## TLDR

After an approval card, Enter can close Host settings and erase a draft endpoint without asking.

## Details

Review hosts-18/l2 at 980938f5ae61e017e233d779d4714804287c4a66

All paths relative to crates/gui/farhelm-gui/src/. Follow hosts/settings/tests.rs
a_card_skips_close_with_a_hidden_endpoint through a permission toggle before focusing Close.
hosts/settings.rs:1356–1386,1548–1558 exclude every save from the destructive mark, including a switch or icon save.
Both Close buttons remain active (1766–1777,1877). Enter queues close at 371–375. Without later input, success retries
it at 1241–1255 and 376–380 lets it through because None hides the URL. This one press needs no further consent. Include
choice_saving when determining whether Close can discard without asking and keep the current page fallback. Check both
exits with the reply held across card return. Additional validation. hosts/settings/tests.rs:3370–3394 establishes the
hidden URL, and 4284–4326 establishes deferred dismissal. focus.rs:3003–3025 prefers the unmarked Close before any
fallback. hosts/INTERNALS.md R-VJ0D4 specifies the delayed close but does not exempt its button from safe return.

Suggested bucket: other, uncommon loss of easily retyped form input. Confidence: confirmed by source only.

Possible coverage: none
