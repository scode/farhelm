# A mode change first reported after menu loss skips the /clear disclosure

Reviewed commit: a54c031a3f46bf7c7c77df22d0ee308fd375c410

## TLDR

After the list becomes unusable, a later change of mode can go unmentioned when clearing the chat.

## Details

Line references are against 9fd2195358b3c2256cf3d5051a9393393a733b61.

Review agy/l8 at `crates/farhelm-supervisor/src/direct_agent/acp.rs:5779`.

Resolved by tracing a Skip permissions opening with a known initial mode. Under
crates/farhelm-supervisor/src/direct_agent, acp.rs:2800-2826 retains that opening. A malformed list still naming the
original mode sets changed false and valid false at 5778-5789. A second malformed list naming a different current ID
reaches 2867-2883 and 3063-3069 but the valid guard skips that comparison. At 5804-5813 changed remains false, so
6077-6104 supplies no disclosure, 6203-6209 permits ordinary clear and 3437-3453 skips the restoration notice. Compare
CONTRACT/direct-agents.md:184 and supervisor direct_agent/CONTRACT.md:2465-2469. acp/tests.rs:5511-5532 repeats the same
changed ID twice, missing a switch on the second report. Compare explicit later reports with the retained opening even
while the menu is unusable, preserving prior disclosure on missing evidence. Check that clear requires review for this
ordering.

Reviewer priority — other, requires successive unusable reports and a change of native mode. Confidence: confirmed by
source inspection only.

Possible overlap — R-BWGME allows loss alone. Here the agent also reports a different current ID.
