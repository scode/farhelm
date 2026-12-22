---
kind: fixed
---

Screen readers can now read notes, hints, warnings and status words that Farhelm drew but left silent, such as billing
notes in Settings, why a tunnel could not be allowed, and what an Antigravity (ACP) session is doing. In an approval
dialog they can also read which host and session are asking, and what the dialog says in Farhelm's own words, for
example that a new Tensorlake sandbox bills while it runs.

This rests on how the accessibility library Farhelm uses reads text on macOS and Linux. Nobody has checked it by
listening to VoiceOver or another screen reader.

Some approval details are still silent: values that wrap or are drawn as a chip, the text inside the command, resume
command, wrapper and prompt boxes, the fixed notes, the reason an answer was refused, and in an agent's Add host
request, who asks and what Add approves.
