---
kind: fixed
---

When several host entries report the same Farhelm ID, Farhelm now checks which entry holds it before naming one in an Uninstall, session, checkout cache or container refusal. The ID looks the same as in Hosts, including any spaces. If Farhelm can’t confirm the entry, it directs you to Hosts without guessing.
