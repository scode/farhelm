---
kind: changed
---

The desktop app's help text, tooltips, dialogs, and error messages have been rewritten in plain language, cutting internal jargon and making labels consistent across settings, the session launcher, templates, hosts, trash, approvals, and Antigravity (ACP).

Context, not a separate entry: the first version of this rewrite, in the 0.48.0 release candidates, made the help for "Skip session confirmations" say that deleting any session with open terminal tabs still asks. It now says "a single session" again: with that setting on, deleting several marked sessions at once does not ask about open tabs. Only the text was wrong; what Farhelm asks about did not change.

Context: release candidates before this change described folder trust in Settings wrongly, saying that restarting always kept a session's trust choice and that every sandbox session trusted its folder. The help now says which launches the switch covers, as 0.47.0 did, in plainer words. What the switch does has not changed.
