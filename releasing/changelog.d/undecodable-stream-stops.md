---
kind: fixed
---

A terminal or directly integrated agent whose connection keeps sending data the app cannot read now stops after six
retries, on the red "Terminal stream error" or "Agent stream error" line with a Reconnect button. Before, it reconnected
forever: either replaying the whole screen every half second, or retrying every 30 seconds behind the reconnecting card.

Context for curation: this only happens when the helm or supervisor sends something malformed (a version mismatch or a
bug), so few people will have seen it. The retries wait 0.5 to 15 seconds, as for any other protocol error; the line
names "an undecodable message".
