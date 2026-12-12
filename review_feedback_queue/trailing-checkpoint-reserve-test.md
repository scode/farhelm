# The checkpoint regression test allows the entire 64-message reserve to disappear

Reviewed commit: e8c8f0ae711a54939abeca3e16fd4453f046b658

## TLDR

The admission test would pass even if the supervisor stopped reserving space for waiting prompts.

## Details

Recorded in `other`. From the trailing review through `f677bd92` (run `f187755b-4a23-460b-8dec-d25b17040ee8`, Codex
`gpt-6.3-astra`, high effort). Source and contract analysis only.

Reviewer `send/s24`, log line 74, reviewed `e8c8f0ae711a54939abeca3e16fd4453f046b658`.

Location — `crates/farhelm-supervisor/src/direct_agent/runtime/tests.rs:310-329`

TLDR A change that leaves no room to release waiting prompts could pass the check intended to protect session recovery.

Details: the test only requires more than 16 prompts accepted, refusal eventually, total at most 4096 and that this
checkpoint decodes. A check that waited for a completely full record before refusing would pass all four.

At tip runtime/tests.rs:305-324, runtime.rs:91-100,801-804, checkpoint.rs:91,366-371.

R-PS4ZX supervisor direct_agent/CONTRACT.md:326-335 “fewer than 64 messages of room remain” names this test. Pin
admission at exactly 64 remaining and refusal at 63 under single-message inputs, including the preexisting startup
intents, or check the resulting space for the permitted releases.

Bucket other. Confirmed test gap only, current viewer admission does check headroom.

possible_cover s1 addresses unbounded automatic replies, different from regression protection for the promised viewer
threshold. proposed_drop false.
