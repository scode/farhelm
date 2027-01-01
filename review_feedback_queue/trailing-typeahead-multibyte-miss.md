# A multibyte miss can disappear and let the following letter highlight the wrong option

Reviewed commit: e9b79ca5e284d8880dfbdfe1931ed02140f3a76e

## TLDR

After a typo, typing more can unexpectedly move the highlight to an option that does not start with the typed text.

## Details

Review report menus-1/l1 on a13308fc7a0988d0df44904a6786e03eeee5252b

Under crates/gui/farhelm-gui/src/, settings/named_credentials.rs:258-276 offers None and user-defined names. Consider
two four-byte ASCII names sharing three initial letters, with None also four bytes. At
components/typeahead.rs:59-76,91-99 a two-byte nonmatching letter after those three exceeds the longest name in bytes.
The matcher saves only the earlier three, so the next ASCII letter can select the second name as if the miss never
happened. components/select.rs:738-764 moves focus to that result. This contradicts R-PNDBS and the stated keep-misses
intent. Verify by tracing the saved prefix. Keep a bounded overflow state until timeout or reset, preserving the
repeated-key exception. The length test checks storage only.

Synthesis adds an ASCII case with changing options. launcher/view/host_picker.rs:149–155,285–304,443–450 accepts typing
while the host registry is still empty. The matcher stores an empty prefix (longest zero). Hosts arriving before the
next character restore the opening highlight but not the lost prefix. The next key searches by itself. See
launcher/view_tests.rs:7144 for an open list receiving hosts. A fixed bounded prefix independent of the current catalog,
with an overflow state, also handles lists growing during a search.

Suggested bucket: other, unusual typing sequence and an explicit pick is still required. Confidence: confirmed by
source.

Possible cover: none

Proposed drop: none
