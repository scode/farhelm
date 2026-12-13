---
kind: fixed
---

When an agent's `farhelm agent notify` reason is far too long, the refusal now gives the same 500-character limit as
the one for a reason that is only slightly too long, instead of telling the agent a notification may carry 2000
bytes.

The supervisor still refuses anything over 2000 bytes before the helm cleans it, so a reason padded with that much
whitespace is still refused even if it would clean down to 500 characters; only the message changed.
