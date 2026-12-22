---
kind: fixed
---

When an agent asks to start a session in a new Tensorlake sandbox, the approval card now shows the sandbox's CPUs,
memory and disk. It also says that Farhelm may have to prepare a snapshot first, which uses a billed temporary sandbox
of up to the same size. Until now, Allow covered both without the card saying so.

Cards for new containers look the same as before, because containers have no sandbox size and no billing.

Plan `agent-launch-env-card-size-prepare` expected no release note. This entry is here because the card changes.
