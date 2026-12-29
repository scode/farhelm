# The dormant supervisor delivery contract promises queueing during Codex Clear but a staged pick causes a refusal

Reviewed commit: 9aa187205d56180c4874c5069033aee1b120e79d

## TLDR

If agent messaging is re-enabled, a prompt sent while clearing a conversation with a staged Codex choice would require a
retry instead of waiting for the surviving conversation. The helm currently blocks agent messaging.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review codex/l10 at `crates/farhelm-supervisor/src/direct_agent/runtime.rs:5452`.

Under crates/farhelm-supervisor/src/direct_agent/, codex/policy.rs:397-403,473-478 and codex.rs:1212-1215 offer
restoration for a pick. codex/open.rs:221-232,317-318 keeps that pick until commit. runtime.rs:5360-5362,5448-5460
expires it and returns an error before queue admission. ../service/core.rs:2596-2607 propagates the conflict. Compare
CONTRACT.md:780-783,2496-2500,2907-2914 (R-D4659, R-BWGME) and CONTRACT/direct-agents.md:878-882 at repository root. The
specific refusal exception names ACP only. Check a remote send between Clear admission and opening against both
outcomes, with a pick still staged. Updated after comparing runtime/tests.rs:12726-12734,12818-12835 (explicitly expects
refusal with a staged pick outside Clear) with :8705-8735 (expects queueing during ordinary Clear). Neither covers their
intersection. Either specify the retry exception in both contracts or preserve visible expiry and admit the prompt under
the normal queue rules.

Reviewer priority — other, dormant contract discrepancy only. Confidence: confirmed by source for supervisor delivery,
no current CLI impact.

Possible overlap — R-JWP00 in CONTRACT/agent-cli-core.md:169,741-747 disables the upstream operation. R-072SE in
CONTRACT/harness-codex.md:251-253 requires visible expiry, not refusal of the intervening work.
