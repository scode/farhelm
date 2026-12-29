# An upgrade that trims a prompt during restore drops its attachment count from delivery warnings

Reviewed commit: 5d8f9419e147966fd1994f6f55130ea92e91b1eb

## TLDR

After an upgrade, a delivery warning can omit files the user needs to reattach and undercount the total.

## Details

Review messages-5/l4 at 5d8f9419e147966fd1994f6f55130ea92e91b1eb introduced the trim observer and omitted it on restore.
Later 76da71620 gives old text new identities, triggering growth.

In crates/farhelm-supervisor/src/direct_agent/, prompts.rs:129–160 initializes missing_files to zero and records the
count when an open prompt's echo is trimmed. runtime.rs:2812 and checkpoint.rs:466 observe live and encode-time trims.
But runtime.rs:933 rebuilds through transcript.rs:1213–1221,1241–1243,1407–1426 with a no-op observer. A nearly full
format 10 transcript with an unanswered split prompt carrying files near the front and later unkeyed text can grow as
checkpoint.rs:824–843,890–936 adds item IDs and revisions and refits the rows. An earlier turn's work need not settle
the split prompt. If this evicts the echo, runtime.rs:1911–1925 has neither paths nor count on exit.
prompts.rs:330–355,396–398 omits the file reminder and counts zero. R-ACCKR permits losing trimmed paths but requires
the count. Pass the observer into transcript reconstruction and cover restore-time growth alongside
runtime/tests.rs:1176.

Suggested bucket: other, rare incorrect warning, files themselves unaffected. Confidence: confirmed by static analysis.

Possible coverage: R-ACCKR allows loss of paths only.
